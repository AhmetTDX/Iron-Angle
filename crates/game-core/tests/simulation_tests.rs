use std::collections::HashMap;
use std::f32::consts::PI;

use game_core::ballistics::{
    compute_impact_angle_deg, evaluate_armor_impact, preview_turret_shot, ImpactOutcome,
    ShotPreview,
};
use game_core::bot::select_bot_target;
use game_core::config::{arena_for_mode, FIXED_DT, SHELL_SPEC, TANK_SPEC};
use game_core::engine::{GameSimulation, ParticipantSpec};
use game_core::math::deg_to_rad;
use game_core::protocol::{
    ArmorFace, ClientMessage, CombatEvent, GameMode, MatchPhase, Nation, PlayerInput, RoomConfig,
    ServerMessage, TankModel, TankModelId, Team, Winner,
};

fn p(id: &str, name: &str, team: Team, is_bot: bool) -> ParticipantSpec {
    ParticipantSpec {
        id: id.to_string(),
        name: name.to_string(),
        team,
        tank_model: TankModelId::TrAltay,
        is_bot,
        difficulty: None,
    }
}

#[test]
fn all_30_tanks_5_nations_6_tiers_and_altay_default() {
    assert_eq!(Nation::ALL.len(), 5);
    assert_eq!(TankModelId::ALL.len(), 30);
    assert_eq!(TankModelId::default(), TankModelId::TrAltay);
    assert_eq!(TANK_SPEC.id, TankModelId::TrAltay);
    assert_eq!(TANK_SPEC.name, "Altay");
    assert_eq!(TANK_SPEC.max_hp, 1780);
    assert_eq!(TANK_SPEC.penetration, 240.0);
    assert_eq!(TANK_SPEC.damage, 345);

    for nation in Nation::ALL {
        let tanks = nation.tanks();
        assert_eq!(tanks.len(), 6);
        for (i, id) in tanks.iter().enumerate() {
            let spec = id.spec();
            assert_eq!(spec.id, *id);
            assert_eq!(spec.nation, nation);
            assert_eq!(spec.tier, (i + 1) as u8);
            assert!(spec.max_hp > 0);
            assert!(spec.armor_front > spec.armor_side && spec.armor_side > spec.armor_rear);
            assert!(spec.hull_turn_speed > 0.0 && spec.turret_turn_speed > 0.0);
            let expected_cost = match spec.tier {
                1 => 0,
                2 => 1500,
                3 => 4000,
                4 => 9000,
                5 => 18000,
                6 => 35000,
                _ => unreachable!(),
            };
            assert_eq!(spec.unlock_cost, expected_cost);
        }
    }
}

#[test]
fn ballistics_flat_pen_38deg_bounce_65deg_auto_ricochet_and_rear_crit() {
    // 1. Flat 0-deg front hit on Altay: 235mm effective vs 240mm pen -> Penetration (345 dmg)
    let flat = evaluate_armor_impact(ArmorFace::Front, 0.0, TANK_SPEC.penetration);
    assert_eq!(flat.outcome, ImpactOutcome::Penetration);
    assert!(!flat.bounces_off);
    assert_eq!(flat.damage, 345);
    assert!(!flat.is_crit);
    assert!((flat.effective_armor - 235.0).abs() < 0.01);

    // 2. 35-deg angled front hit: 235 / cos(35°) ~= 286.9mm > 240mm pen -> Ricochet!
    let angled = evaluate_armor_impact(ArmorFace::Front, 35.0, TANK_SPEC.penetration);
    assert_eq!(angled.outcome, ImpactOutcome::Ricochet);
    assert!(angled.bounces_off);
    assert_eq!(angled.damage, 0);
    assert!(angled.effective_armor > 285.0 && angled.effective_armor < 289.0);

    // 3. 65-deg auto-ricochet even against thin 60mm rear armor!
    let auto = evaluate_armor_impact(ArmorFace::Rear, 65.0, TANK_SPEC.penetration);
    assert_eq!(auto.outcome, ImpactOutcome::AutoRicochet);
    assert!(auto.bounces_off);
    assert_eq!(auto.damage, 0);

    // 4. Flat rear hit -> 1.25x crit = round(345 * 1.25) = 431 dmg
    let rear = evaluate_armor_impact(ArmorFace::Rear, 5.0, TANK_SPEC.penetration);
    assert_eq!(rear.outcome, ImpactOutcome::Penetration);
    assert!(rear.is_crit);
    assert_eq!(rear.damage, 431);
}

#[test]
fn sim_1v1_flat_pen_vs_angled_front_bounce_and_auto_ricochet() {
    let config = RoomConfig::for_mode(GameMode::OneVsOne);
    let participants = vec![
        p("p1", "Oyuncu 1", Team::Blue, false),
        p("p2", "Oyuncu 2", Team::Red, false),
    ];

    // Case A: Flat front shot penetrates
    let mut sim = GameSimulation::new(config.clone(), &participants, 1);
    {
        let s = sim.tank_by_id_mut("p1").unwrap();
        s.x = 200.0;
        s.y = 550.0;
        s.hull_angle = 0.0;
        s.turret_angle = 0.0;
        s.reload_timer = 0.0;
    }
    {
        let t = sim.tank_by_id_mut("p2").unwrap();
        t.x = 460.0;
        t.y = 550.0;
        t.hull_angle = PI; // Front faces directly west toward p1 (0 deg impact)
        t.turret_angle = PI;
    }

    let mut inputs = HashMap::new();
    inputs.insert(
        "p1".to_string(),
        PlayerInput {
            aim_x: 460.0,
            aim_y: 550.0,
            fire: true,
            ..Default::default()
        },
    );

    let mut saw_pen = false;
    for step_idx in 0..40 {
        let step_inputs = if step_idx == 0 {
            inputs.clone()
        } else {
            HashMap::new()
        };
        for ev in sim.step(&step_inputs, FIXED_DT) {
            if let CombatEvent::Penetration {
                target_id,
                face,
                damage,
                ..
            } = ev
            {
                assert_eq!(target_id, "p2");
                assert_eq!(face, ArmorFace::Front);
                assert_eq!(damage, TANK_SPEC.damage);
                saw_pen = true;
            }
        }
    }
    assert!(saw_pen, "Flat front shot should penetrate");
    assert_eq!(
        sim.tank_by_id("p2").unwrap().hp,
        TANK_SPEC.max_hp - TANK_SPEC.damage
    );

    // Case B: 38-deg diamond-angled front glacis bounces!
    // Front center of target at (460, 550) with hull_angle = PI - 38 deg is at y = 550 + 38*sin(38°) ~= 573.4
    let mut sim_b = GameSimulation::new(config.clone(), &participants, 1);
    {
        let s = sim_b.tank_by_id_mut("p1").unwrap();
        s.x = 200.0;
        s.y = 573.0;
        s.hull_angle = 0.0;
        s.turret_angle = 0.0;
        s.reload_timer = 0.0;
    }
    {
        let t = sim_b.tank_by_id_mut("p2").unwrap();
        t.x = 460.0;
        t.y = 550.0;
        // Front normal points at PI - 38 deg => ray along +X at y=573 hits front face at 38 deg!
        t.hull_angle = PI - deg_to_rad(38.0);
        t.turret_angle = PI;
    }

    let mut inputs_b = HashMap::new();
    inputs_b.insert(
        "p1".to_string(),
        PlayerInput {
            aim_x: 460.0,
            aim_y: 573.0,
            fire: true,
            ..Default::default()
        },
    );

    // Verify preview_turret_shot agrees BEFORE firing!
    let snap_b = sim_b.snapshot();
    let preview = preview_turret_shot(
        &snap_b.tanks[0],
        &snap_b.tanks,
        &sim_b.arena().obstacles,
        1400.0,
    );
    match preview {
        ShotPreview::Tank { eval, .. } => {
            assert_eq!(eval.face, ArmorFace::Front);
            assert_eq!(eval.outcome, ImpactOutcome::Ricochet);
            assert!(eval.bounces_off);
        }
        other => panic!("Expected ShotPreview::Tank, got {:?}", other),
    }

    let mut saw_ricochet = false;
    for step_idx in 0..40 {
        let step_inputs = if step_idx == 0 {
            inputs_b.clone()
        } else {
            HashMap::new()
        };
        for ev in sim_b.step(&step_inputs, FIXED_DT) {
            if let CombatEvent::Ricochet {
                target_id,
                face,
                is_auto,
                ..
            } = ev
            {
                assert_eq!(target_id, "p2");
                assert_eq!(face, ArmorFace::Front);
                assert!(!is_auto);
                saw_ricochet = true;
            }
        }
    }
    assert!(saw_ricochet, "38-deg front armor should bounce AP shell");
    assert_eq!(sim_b.tank_by_id("p2").unwrap().hp, TANK_SPEC.max_hp);
    assert_eq!(sim_b.tank_by_id("p2").unwrap().stats.ricochets_deflected, 1);

    // Case C: 68-deg grazing shot onto side triggers auto-ricochet!
    let mut sim_c = GameSimulation::new(config, &participants, 1);
    {
        let s = sim_c.tank_by_id_mut("p1").unwrap();
        s.x = 200.0;
        s.y = 520.0;
        s.hull_angle = 0.0;
        s.turret_angle = 0.0;
        s.reload_timer = 0.0;
    }
    {
        let t = sim_c.tank_by_id_mut("p2").unwrap();
        t.x = 460.0;
        t.y = 550.0;
        // Hull angled -22 deg => ray along +X at y=520 enters the -Y side face at 68 deg (>= 64 deg auto-ricochet)!
        t.hull_angle = deg_to_rad(-22.0);
        t.turret_angle = PI;
    }
    let mut inputs_c = HashMap::new();
    inputs_c.insert(
        "p1".to_string(),
        PlayerInput {
            aim_x: 460.0,
            aim_y: 520.0,
            fire: true,
            ..Default::default()
        },
    );

    let mut saw_auto = false;
    for step_idx in 0..40 {
        let step_inputs = if step_idx == 0 {
            inputs_c.clone()
        } else {
            HashMap::new()
        };
        for ev in sim_c.step(&step_inputs, FIXED_DT) {
            if let CombatEvent::Ricochet { face, is_auto, .. } = ev {
                assert_eq!(face, ArmorFace::Side);
                assert!(is_auto, "Expected auto-ricochet at >= 64 deg");
                saw_auto = true;
            }
        }
    }
    assert!(saw_auto, "68-deg grazing side hit should auto-ricochet");
    assert_eq!(sim_c.tank_by_id("p2").unwrap().hp, TANK_SPEC.max_hp);
}

#[test]
fn wall_ricochet_triggers_at_shallow_grazing_angle() {
    let config = RoomConfig::for_mode(GameMode::OneVsOne);
    let participants = vec![
        p("p1", "Shooter", Team::Blue, false),
        p("p2", "Target", Team::Red, false),
    ];
    let mut sim = GameSimulation::new(config, &participants, 1);

    // left_top_wall is at x=430..575, y=210..278 (bottom face normal = (0, 1))
    // Shoot from (330, 315) aimed slightly up-right (~15 deg above horizontal => 75 deg from wall normal >= 66 deg!)
    let aim_angle = deg_to_rad(-15.0);
    {
        let s = sim.tank_by_id_mut("p1").unwrap();
        s.x = 330.0;
        s.y = 315.0;
        s.hull_angle = 0.0;
        s.turret_angle = aim_angle;
        s.reload_timer = 0.0;
    }

    let impact_check = compute_impact_angle_deg(aim_angle.cos(), aim_angle.sin(), 0.0, 1.0);
    assert!(
        impact_check >= SHELL_SPEC.wall_ricochet_deg,
        "Expected grazing angle >= 66 deg, got {}",
        impact_check
    );

    let mut inputs = HashMap::new();
    inputs.insert(
        "p1".to_string(),
        PlayerInput {
            aim_x: 330.0 + aim_angle.cos() * 400.0,
            aim_y: 315.0 + aim_angle.sin() * 400.0,
            fire: true,
            ..Default::default()
        },
    );

    let mut saw_wall_ricochet = false;
    for step_idx in 0..45 {
        let step_inputs = if step_idx == 0 {
            inputs.clone()
        } else {
            HashMap::new()
        };
        for ev in sim.step(&step_inputs, FIXED_DT) {
            if let CombatEvent::WallRicochet {
                impact_angle_deg, ..
            } = ev
            {
                assert!(impact_angle_deg >= 66);
                saw_wall_ricochet = true;
            }
        }
    }
    assert!(saw_wall_ricochet, "Shallow wall shot should ricochet off obstacle");
}

#[test]
fn two_vs_two_no_friendly_fire_bot_targeting_and_team_victory() {
    let config = RoomConfig::for_mode(GameMode::TwoVsTwo);
    assert!(!config.friendly_fire);

    let participants = vec![
        p("b1", "Mavi 1", Team::Blue, false),
        p("b2", "Mavi 2", Team::Blue, true),
        p("r1", "Kırmızı 1", Team::Red, false),
        p("r2", "Kırmızı 2", Team::Red, false),
    ];
    let mut sim = GameSimulation::new(config, &participants, 1);

    // Put b1, b2, and r1 in a horizontal line on y=380 so b1 shoots THROUGH teammate b2 to hit enemy r1!
    {
        let b1 = sim.tank_by_id_mut("b1").unwrap();
        b1.x = 200.0;
        b1.y = 380.0;
        b1.hull_angle = 0.0;
        b1.turret_angle = 0.0;
        b1.reload_timer = 0.0;
    }
    {
        let b2 = sim.tank_by_id_mut("b2").unwrap();
        b2.x = 340.0;
        b2.y = 380.0;
        b2.hull_angle = 0.0;
        b2.turret_angle = 0.0;
    }
    {
        let r1 = sim.tank_by_id_mut("r1").unwrap();
        r1.x = 520.0;
        r1.y = 380.0;
        r1.hull_angle = PI;
        r1.turret_angle = PI;
        r1.hp = 200; // One pen will destroy r1
    }
    {
        let r2 = sim.tank_by_id_mut("r2").unwrap();
        r2.x = 1780.0;
        r2.y = 880.0;
    }

    // Verify bot b2 never targets its teammate b1
    let snap = sim.snapshot();
    let b2_snap = snap.tanks.iter().find(|t| t.id == "b2").unwrap();
    let bot_target = select_bot_target(b2_snap, &snap.tanks, GameMode::TwoVsTwo, &sim.arena().obstacles)
        .expect("Bot should find an enemy target");
    assert_eq!(bot_target.team, Team::Red);

    // Fire b1 toward r1 through b2
    let mut inputs = HashMap::new();
    inputs.insert(
        "b1".to_string(),
        PlayerInput {
            aim_x: 520.0,
            aim_y: 380.0,
            fire: true,
            ..Default::default()
        },
    );
    // Keep b2 stationary during this test shot
    inputs.insert("b2".to_string(), PlayerInput::default());

    for step_idx in 0..40 {
        let mut step_inputs = HashMap::new();
        step_inputs.insert("b2".to_string(), PlayerInput::default());
        if step_idx == 0 {
            step_inputs.insert("b1".to_string(), inputs["b1"]);
        }
        sim.step(&step_inputs, FIXED_DT);
    }

    // Teammate b2 took 0 damage, enemy r1 was destroyed, match STILL Playing because r2 is alive!
    assert_eq!(sim.tank_by_id("b2").unwrap().hp, TANK_SPEC.max_hp);
    assert!(!sim.tank_by_id("r1").unwrap().alive);
    assert_eq!(sim.tank_by_id("b1").unwrap().stats.kills, 1);
    assert_eq!(sim.phase(), MatchPhase::Playing);

    // Now eliminate r2 -> Blue team wins!
    {
        let b1 = sim.tank_by_id_mut("b1").unwrap();
        b1.x = 1480.0;
        b1.y = 880.0;
        b1.turret_angle = 0.0;
        b1.reload_timer = 0.0;
    }
    {
        let r2 = sim.tank_by_id_mut("r2").unwrap();
        r2.hp = 150;
        r2.hull_angle = PI;
    }

    let mut round_over_winner = None;
    for step_idx in 0..40 {
        let mut step_inputs = HashMap::new();
        step_inputs.insert("b2".to_string(), PlayerInput::default());
        if step_idx == 0 {
            step_inputs.insert(
                "b1".to_string(),
                PlayerInput {
                    aim_x: 1780.0,
                    aim_y: 880.0,
                    fire: true,
                    ..Default::default()
                },
            );
        }
        for ev in sim.step(&step_inputs, FIXED_DT) {
            if let CombatEvent::RoundOver { summary } = ev {
                round_over_winner = Some(summary.winner);
            }
        }
    }

    assert_eq!(sim.phase(), MatchPhase::RoundOver);
    assert_eq!(round_over_winner, Some(Winner::Team { team: Team::Blue }));
    assert_eq!(sim.snapshot().scoreboard.blue_score, 1);
    assert_eq!(sim.snapshot().scoreboard.red_score, 0);
}

#[test]
fn ffa_six_players_leaderboard_and_last_tank_standing_victory() {
    let config = RoomConfig::for_mode(GameMode::FreeForAll);
    let arena = arena_for_mode(GameMode::FreeForAll);
    assert_eq!(arena.spawns.len(), 6);

    let participants: Vec<ParticipantSpec> = (0..6)
        .map(|i| p(&format!("p{}", i), &format!("Tank {}", i), Team::Free(i as u8), false))
        .collect();

    let mut sim = GameSimulation::new(config, &participants, 1);
    assert_eq!(sim.tanks().len(), 6);

    // Verify all 6 spawns are cleanly separated from obstacles
    for t in sim.tanks() {
        for o in &sim.arena().obstacles {
            assert!(
                game_core::math::resolve_obb_vs_aabb(
                    t.x,
                    t.y,
                    t.hull_angle,
                    TANK_SPEC.half_length,
                    TANK_SPEC.half_width,
                    o,
                )
                .is_none(),
                "FFA spawn {} overlaps obstacle {}",
                t.id,
                o.id
            );
        }
    }

    // Eliminate tanks p2..p5, leaving p0 vs p1
    for i in 2..6 {
        let t = sim.tank_by_id_mut(&format!("p{}", i)).unwrap();
        t.hp = 0;
        t.alive = false;
    }

    // Position p0 to finish p1
    {
        let p0 = sim.tank_by_id_mut("p0").unwrap();
        p0.x = 200.0;
        p0.y = 750.0;
        p0.hull_angle = 0.0;
        p0.turret_angle = 0.0;
        p0.reload_timer = 0.0;
    }
    {
        let p1 = sim.tank_by_id_mut("p1").unwrap();
        p1.x = 460.0;
        p1.y = 750.0;
        p1.hull_angle = PI;
        p1.hp = 180;
    }

    let mut winner = None;
    for step_idx in 0..40 {
        let mut step_inputs = HashMap::new();
        if step_idx == 0 {
            step_inputs.insert(
                "p0".to_string(),
                PlayerInput {
                    aim_x: 460.0,
                    aim_y: 750.0,
                    fire: true,
                    ..Default::default()
                },
            );
        }
        for ev in sim.step(&step_inputs, FIXED_DT) {
            if let CombatEvent::RoundOver { summary } = ev {
                winner = Some(summary.winner);
            }
        }
    }

    assert_eq!(sim.phase(), MatchPhase::RoundOver);
    assert_eq!(
        winner,
        Some(Winner::Player {
            player_id: "p0".to_string(),
            name: "Tank 0".to_string()
        })
    );

    let snap = sim.snapshot();
    assert_eq!(snap.scoreboard.entries[0].player_id, "p0");
    assert_eq!(snap.scoreboard.entries[0].kills, 1);
    assert_eq!(snap.scoreboard.entries[0].score, 1);
}

#[test]
fn protocol_json_roundtrip() {
    let msg = ClientMessage::CreateRoom {
        player_name: "Komutan".to_string(),
        config: RoomConfig::for_mode(GameMode::TwoVsTwo),
        tank_model: TankModel::DeLeopard1A5,
    };
    let json = serde_json::to_string(&msg).unwrap();
    let decoded: ClientMessage = serde_json::from_str(&json).unwrap();
    match decoded {
        ClientMessage::CreateRoom {
            player_name,
            config,
            tank_model,
        } => {
            assert_eq!(player_name, "Komutan");
            assert_eq!(config.mode, GameMode::TwoVsTwo);
            assert_eq!(config.max_players, 4);
            assert_eq!(tank_model, TankModel::DeLeopard1A5);
        }
        _ => panic!("Wrong variant"),
    }

    let err = ServerMessage::Error {
        code: "ROOM_NOT_FOUND".to_string(),
        message: "Oda bulunamadı".to_string(),
    };
    let err_json = serde_json::to_string(&err).unwrap();
    let err_dec: ServerMessage = serde_json::from_str(&err_json).unwrap();
    match err_dec {
        ServerMessage::Error { code, .. } => assert_eq!(code, "ROOM_NOT_FOUND"),
        _ => panic!("Wrong variant"),
    }
}

#[test]
fn all_arena_spawns_clear_of_obstacles_and_deterministic_bot_ai() {
    for mode in [GameMode::OneVsOne, GameMode::TwoVsTwo, GameMode::FreeForAll] {
        let arena = arena_for_mode(mode);
        let margin = TANK_SPEC.half_length.max(TANK_SPEC.half_width) + 6.0;
        for sp in &arena.spawns {
            assert!(sp.x >= margin && sp.x <= arena.world_width - margin);
            assert!(sp.y >= margin && sp.y <= arena.world_height - margin);
            for o in &arena.obstacles {
                assert!(
                    game_core::math::resolve_obb_vs_aabb(
                        sp.x,
                        sp.y,
                        sp.hull_angle,
                        TANK_SPEC.half_length,
                        TANK_SPEC.half_width,
                        o,
                    )
                    .is_none(),
                    "{:?} spawn ({},{}) overlaps obstacle {}",
                    mode,
                    sp.x,
                    sp.y,
                    o.id
                );
            }
        }

        // Run two identical bot simulations for 180 ticks and assert exact determinism
        let config = RoomConfig::for_mode(mode);
        let participants: Vec<ParticipantSpec> = arena
            .spawns
            .iter()
            .enumerate()
            .map(|(i, sp)| p(&format!("bot_{}", i), &format!("Bot {}", i), sp.team, true))
            .collect();

        let mut sim_a = GameSimulation::new(config.clone(), &participants, 1);
        let mut sim_b = GameSimulation::new(config, &participants, 1);
        let empty = HashMap::new();
        for _ in 0..180 {
            sim_a.step(&empty, FIXED_DT);
            sim_b.step(&empty, FIXED_DT);
        }

        let snap_a = sim_a.snapshot();
        let snap_b = sim_b.snapshot();
        assert_eq!(snap_a.tick, 180);
        for (ta, tb) in snap_a.tanks.iter().zip(snap_b.tanks.iter()) {
            assert!(ta.x.is_finite() && ta.y.is_finite());
            assert_eq!(ta.x.to_bits(), tb.x.to_bits(), "Non-deterministic X in {:?}", mode);
            assert_eq!(ta.y.to_bits(), tb.y.to_bits(), "Non-deterministic Y in {:?}", mode);
            assert_eq!(
                ta.hull_angle.to_bits(),
                tb.hull_angle.to_bits(),
                "Non-deterministic hull_angle in {:?}",
                mode
            );
            assert_eq!(ta.hp, tb.hp);
        }
    }
}

#[test]
fn atgm_never_ricochets_at_steep_angle_and_hits_harder_than_sabots() {
    // Verify all 10 Light/IFV ATGM damage values out-damage top-tier MBT sabots (360 max)
    let ifv_models = [
        TankModelId::TrAcv15Aic,
        TankModelId::TrParsIv8x8,
        TankModelId::RuBmp2m,
        TankModelId::RuBtr90,
        TankModelId::UsM3a3Bradley,
        TankModelId::UsStrykerM1134,
        TankModelId::DeMarder1a3,
        TankModelId::DeWiesel1a2Tow,
        TankModelId::UkFv510Warrior,
        TankModelId::UkAjax,
    ];
    let max_mbt_sabot = TankModelId::RuT90MProryv.spec().damage; // 360
    let wiesel_dmg = TankModelId::DeWiesel1a2Tow.spec().atgm.unwrap().damage;
    for model in ifv_models {
        let atgm = model.spec().atgm.expect("IFV must have AtgmSpec");
        assert!(
            atgm.damage > 380 && atgm.damage > max_mbt_sabot,
            "{:?} ATGM dmg {} should exceed 380 and max MBT sabot {}",
            model,
            atgm.damage,
            max_mbt_sabot
        );
        assert!(
            atgm.damage <= wiesel_dmg,
            "Wiesel TOW ({}) should remain highest ATGM damage, {:?} had {}",
            wiesel_dmg,
            model,
            atgm.damage
        );
    }

    // Live simulation test: Bradley fires ATGM into a 75-deg steeply angled Tier 6 Altay
    let config = RoomConfig::for_mode(GameMode::OneVsOne);
    let participants = vec![
        ParticipantSpec {
            id: "ifv".to_string(),
            name: "Bradley".to_string(),
            team: Team::Blue,
            tank_model: TankModelId::UsM3a3Bradley,
            is_bot: false,
            difficulty: None,
        },
        ParticipantSpec {
            id: "mbt".to_string(),
            name: "Altay".to_string(),
            team: Team::Red,
            tank_model: TankModelId::TrAltay,
            is_bot: false,
            difficulty: None,
        },
    ];

    let mut sim = GameSimulation::new(config, &participants, 1);
    {
        let s = sim.tank_by_id_mut("ifv").unwrap();
        s.x = 200.0;
        s.y = 520.0;
        s.hull_angle = 0.0;
        s.turret_angle = 0.0;
        s.atgm_cooldown = 0.0;
    }
    {
        let t = sim.tank_by_id_mut("mbt").unwrap();
        t.x = 460.0;
        t.y = 560.0;
        // ATGM launches from pod at (226, 532) straight East (+X).
        // With hull_angle = -15 deg, ray hits the -Y side plate at a 75-deg grazing angle!
        t.hull_angle = deg_to_rad(-15.0);
        t.turret_angle = PI;
    }

    let mut fire_inputs = HashMap::new();
    fire_inputs.insert(
        "ifv".to_string(),
        PlayerInput {
            aim_x: 1200.0,
            aim_y: 532.0,
            fire_atgm: true,
            ..Default::default()
        },
    );
    let mut guide_inputs = HashMap::new();
    guide_inputs.insert(
        "ifv".to_string(),
        PlayerInput {
            aim_x: 1200.0,
            aim_y: 532.0,
            ..Default::default()
        },
    );

    let mut saw_pen = false;
    let mut saw_ricochet = false;
    let mut recorded_angle = 0;
    let mut recorded_damage = 0;

    for step_idx in 0..70 {
        let step_inputs = if step_idx == 0 {
            &fire_inputs
        } else {
            &guide_inputs
        };
        for ev in sim.step(step_inputs, FIXED_DT) {
            match ev {
                CombatEvent::Penetration {
                    target_id,
                    damage,
                    impact_angle_deg,
                    ..
                } if target_id == "mbt" => {
                    saw_pen = true;
                    recorded_angle = impact_angle_deg;
                    recorded_damage = damage;
                }
                CombatEvent::Ricochet { target_id, .. } if target_id == "mbt" => {
                    saw_ricochet = true;
                }
                _ => {}
            }
        }
    }

    assert!(!saw_ricochet, "ATGM must NEVER ricochet off steeply angled armor");
    assert!(saw_pen, "ATGM should penetrate steeply angled tank");
    assert!(
        recorded_angle >= 70,
        "Expected steep impact angle >= 70 deg, got {}",
        recorded_angle
    );
    assert!(
        recorded_damage > 380,
        "Expected ATGM damage > 380, got {}",
        recorded_damage
    );
    assert_eq!(
        recorded_damage,
        TankModelId::UsM3a3Bradley.spec().atgm.unwrap().damage
    );
    assert_eq!(
        sim.tank_by_id("mbt").unwrap().hp,
        TankModelId::TrAltay.spec().max_hp - recorded_damage
    );
    assert_eq!(
        sim.tank_by_id("mbt").unwrap().stats.ricochets_deflected,
        0
    );
}
