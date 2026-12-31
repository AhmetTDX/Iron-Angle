use game_core::protocol::{TankModelId, TankSnapshot};
use gpui::{px, PathBuilder, Window};

use super::{fill_screen_circle_quad, hex_hsla, stroke_screen_circle_quad, Canvas25D, TankPalette};

impl Canvas25D {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_hull_uk(
        &self,
        window: &mut Window,
        tank: &TankSnapshot,
        palette: &TankPalette,
        realistic_paint: bool,
        vhx: f32,
        vhy: f32,
        hc: f32,
        hs: f32,
        hull_lift: f32,
    ) {
        let ink = hex_hsla(0x0d1217, 0.96);
        let bevel_lift = hull_lift + 2.5;
        let model = tank.tank_model;

        // Shared 2.5D extruded hull bevel helper (dark lower wall + main deck + crisp ink)
        let draw_extruded_poly = |window: &mut Window, poly: &[(f32, f32)]| {
            self.fill_rot_poly(window, tank.x, tank.y, tank.hull_angle, poly, bevel_lift, palette.hull_dark);
            self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, poly, bevel_lift, 1.5, ink);
            self.fill_rot_poly(window, tank.x, tank.y, tank.hull_angle, poly, hull_lift, palette.hull_main);
        };

        let paint_baor_camo = |window: &mut Window| {
            if !realistic_paint {
                return;
            }
            let charcoal = hex_hsla(0x1d211d, 0.78);
            self.fill_rot_poly(
                window, tank.x, tank.y, tank.hull_angle,
                &[(5.0, -vhy + 5.0), (24.0, -vhy + 6.5), (19.0, 4.0), (2.0, -2.5)],
                hull_lift, charcoal,
            );
            self.fill_rot_poly(
                window, tank.x, tank.y, tank.hull_angle,
                &[(-26.0, 2.5), (-6.0, -1.0), (-4.0, vhy - 5.2), (-27.0, vhy - 6.0)],
                hull_lift, charcoal,
            );
        };

        match model {
            // =====================================================================
            // 1. UK CENTURION Mk.10 — Heavy segmented Bazooka skirts + British boxy hull
            // =====================================================================
            TankModelId::UkCenturionMk10 => {
                // Heavy segmented Bazooka side skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 0.8, vhx * 2.0 - 2.0, 5.6, hull_lift + 1.1);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 4.8, vhx * 2.0 - 2.0, 5.6, hull_lift + 1.1);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, -vhy - 0.8, vhx * 2.0 - 2.0, 5.6, hull_lift + 1.1, 1.4, ink);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, vhy - 4.8, vhx * 2.0 - 2.0, 5.6, hull_lift + 1.1, 1.4, ink);

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 0.5, -vhy + 5.6),
                    (vhx + 0.5, vhy - 5.6),
                    (vhx - 4.5, vhy - 4.2),
                    (-vhx + 2.0, vhy - 4.2),
                    (-vhx + 0.8, vhy - 6.6),
                    (-vhx + 0.8, -vhy + 6.6),
                    (-vhx + 2.0, -vhy + 4.2),
                    (vhx - 4.5, -vhy + 4.2),
                ];
                draw_extruded_poly(window, &hull_poly);
                // Sloped front glacis bevel highlight
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.5, -vhy + 6.0, 12.0, vhy * 2.0 - 12.0, hull_lift, palette.hull_top.opacity(0.46));
                self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.6, ink);

                // Skirt panel dividers + right-front driver hatch
                let mut seam = PathBuilder::stroke(px((1.1 * self.zoom).max(0.8)));
                for i in 1..5 {
                    let sx = -vhx + 1.0 + (vhx * 2.0 - 2.0) * (i as f32 / 5.0);
                    seam.move_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, sx, -vhy - 0.8, hull_lift + 1.1));
                    seam.line_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, sx, -vhy + 4.8, hull_lift + 1.1));
                    seam.move_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, sx, vhy - 4.8, hull_lift + 1.1));
                    seam.line_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, sx, vhy + 0.8, hull_lift + 1.1));
                }
                if let Ok(path) = seam.build() {
                    window.paint_path(path, ink);
                }
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.0, 3.8, 5.5, 6.0, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.0, 3.8, 5.5, 6.0, hull_lift, 1.1, ink);

                // Twin Centurion rear louver deck bays
                for &dy in &[-13.5, 1.8] {
                    self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.8, dy, 16.5, 11.7, hull_lift, hex_hsla(0x131922, 0.88));
                    self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.8, dy, 16.5, 11.7, hull_lift, 1.1, ink);
                }
            }

            // =====================================================================
            // 2. UK CHIEFTAIN Mk.10 — Elongated sleek hull, BAOR camo, Bazooka skirts
            // =====================================================================
            TankModelId::UkChieftainMk10 => {
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 1.0, vhx * 2.0 - 1.8, 5.8, hull_lift + 1.0);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 4.8, vhx * 2.0 - 1.8, 5.8, hull_lift + 1.0);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, -vhy - 1.0, vhx * 2.0 - 1.8, 5.8, hull_lift + 1.0, 1.4, ink);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, vhy - 4.8, vhx * 2.0 - 1.8, 5.8, hull_lift + 1.0, 1.4, ink);

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.8, -vhy + 6.4),
                    (vhx + 1.8, vhy - 6.4),
                    (vhx - 6.0, vhy - 4.2),
                    (-vhx + 1.8, vhy - 4.2),
                    (-vhx + 0.8, vhy - 6.4),
                    (-vhx + 0.8, -vhy + 6.4),
                    (-vhx + 1.8, -vhy + 4.2),
                    (vhx - 6.0, -vhy + 4.2),
                ];
                draw_extruded_poly(window, &hull_poly);
                paint_baor_camo(window);
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 13.5, -vhy + 6.6, 14.0, vhy * 2.0 - 13.2, hull_lift, palette.hull_top.opacity(0.42));
                self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.6, ink);

                // Central reclining driver hatch + triple longitudinal rear engine louvers
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.5, -3.5, 5.6, 7.0, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.5, -3.5, 5.6, 7.0, hull_lift, 1.0, ink);
                for &dy in &[-14.2, -3.8, 6.6] {
                    self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.8, dy, 17.5, 7.6, hull_lift, hex_hsla(0x131922, 0.88));
                    self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.8, dy, 17.5, 7.6, hull_lift, 1.0, ink);
                }
            }

            // =====================================================================
            // 3. UK VICKERS MBT Mk.3 — Clean angular British export MBT hull
            // =====================================================================
            TankModelId::UkVickersMbtMk3 => {
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.5, -vhy - 0.6, vhx * 2.0 - 3.0, 5.0, hull_lift + 1.1);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.5, vhy - 4.4, vhx * 2.0 - 3.0, 5.0, hull_lift + 1.1);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.5, -vhy - 0.6, vhx * 2.0 - 3.0, 5.0, hull_lift + 1.1, 1.3, ink);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.5, vhy - 4.4, vhx * 2.0 - 3.0, 5.0, hull_lift + 1.1, 1.3, ink);

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.0, -vhy + 6.2),
                    (vhx + 1.0, vhy - 6.2),
                    (vhx - 5.2, vhy - 4.0),
                    (-vhx + 1.8, vhy - 4.0),
                    (-vhx + 0.8, vhy - 6.2),
                    (-vhx + 0.8, -vhy + 6.2),
                    (-vhx + 1.8, -vhy + 4.0),
                    (vhx - 5.2, -vhy + 4.0),
                ];
                draw_extruded_poly(window, &hull_poly);
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.0, -vhy + 6.4, 12.2, vhy * 2.0 - 12.8, hull_lift, palette.hull_top.opacity(0.48));
                self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.6, ink);

                // Clean side stowage bins + twin rear engine radiator decks
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.5, -13.2, 16.0, 11.4, hull_lift, hex_hsla(0x131922, 0.86));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.5, 1.8, 16.0, 11.4, hull_lift, hex_hsla(0x131922, 0.86));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.5, -13.2, 16.0, 11.4, hull_lift, 1.0, ink);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.5, 1.8, 16.0, 11.4, hull_lift, 1.0, ink);
            }

            // =====================================================================
            // 4. UK FV510 WARRIOR — Desert Sand Tan tall boxy tracked IFV + Chobham panels
            // =====================================================================
            TankModelId::UkFv510Warrior => {
                // Thick bolt-on Desert Sand Chobham side armor skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.5, -vhy - 0.8, vhx * 2.0 - 3.0, 5.0, hull_lift + 1.0);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.5, vhy - 4.2, vhx * 2.0 - 3.0, 5.0, hull_lift + 1.0);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.5, -vhy - 0.8, vhx * 2.0 - 3.0, 5.0, hull_lift + 1.0, 1.4, ink);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.5, vhy - 4.2, vhx * 2.0 - 3.0, 5.0, hull_lift + 1.0, 1.4, ink);

                // Tall boxy sloped-nose British IFV hull
                let hull_poly: [(f32, f32); 6] = [
                    (vhx + 2.0, -vhy + 6.4),
                    (vhx + 2.0, vhy - 6.4),
                    (vhx - 8.5, vhy - 3.4),
                    (-vhx + 1.2, vhy - 3.4),
                    (-vhx + 1.2, -vhy + 3.4),
                    (vhx - 8.5, -vhy + 3.4),
                ];
                draw_extruded_poly(window, &hull_poly);
                // Bright desert sand front glacis bevel
                self.fill_rot_poly(
                    window, tank.x, tank.y, tank.hull_angle,
                    &[(vhx + 1.2, -vhy + 6.6), (vhx + 1.2, vhy - 6.6), (vhx - 9.0, vhy - 4.4), (vhx - 9.0, -vhy + 4.4)],
                    hull_lift, palette.hull_top.opacity(0.55),
                );
                self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.6, ink);

                // Front-right engine intake louver + front-left driver hatch
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.5, 2.0, 10.5, 11.5, hull_lift, hex_hsla(0x131922, 0.86));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.5, 2.0, 10.5, 11.5, hull_lift, 1.0, ink);
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.0, -11.5, 6.2, 6.8, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.0, -11.5, 6.2, 6.8, hull_lift, 1.0, ink);

                // Rear troop compartment twin roof hatches
                for &dy in &[-10.8, 1.4] {
                    self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.2, dy, 12.2, 9.4, hull_lift, palette.hull_top.opacity(0.45));
                    self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.2, dy, 12.2, 9.4, hull_lift, 1.1, ink);
                }
            }

            // =====================================================================
            // 5. UK CHALLENGER 2 — Olive-Tan heavy Dorchester skirts + twin rear fuel drums
            // =====================================================================
            TankModelId::UkChallenger2 => {
                // Thick Dorchester armored side skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 1.4, vhx * 2.0 - 1.4, 6.4, hull_lift + 0.8);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 5.0, vhx * 2.0 - 1.4, 6.4, hull_lift + 0.8);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, -vhy - 1.4, vhx * 2.0 - 1.4, 6.4, hull_lift + 0.8, 1.5, ink);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, vhy - 5.0, vhx * 2.0 - 1.4, 6.4, hull_lift + 0.8, 1.5, ink);

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.4, -vhy + 5.8),
                    (vhx + 1.4, vhy - 5.8),
                    (vhx - 4.5, vhy - 4.2),
                    (-vhx + 1.4, vhy - 4.2),
                    (-vhx + 0.6, vhy - 6.2),
                    (-vhx + 0.6, -vhy + 6.2),
                    (-vhx + 1.4, -vhy + 4.2),
                    (vhx - 4.5, -vhy + 4.2),
                ];
                draw_extruded_poly(window, &hull_poly);
                // Heavy front Dorchester glacis applique block
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.0, -vhy + 5.8, 12.4, vhy * 2.0 - 11.6, hull_lift, palette.hull_top.opacity(0.55));
                self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.7, ink);

                // Rear engine grilles + signature Challenger twin armored rear fuel drums!
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, -14.8, 16.5, 29.6, hull_lift, hex_hsla(0x131922, 0.88));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, -14.8, 16.5, 29.6, hull_lift, 1.1, ink);
                for &dy in &[-15.6, 4.4] {
                    self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 3.8, dy, 5.8, 11.2, hull_lift + 0.6, palette.hull_dark);
                    self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 3.8, dy, 5.8, 11.2, hull_lift + 0.6, 1.3, ink);
                }
            }

            // =====================================================================
            // 6. UK CHALLENGER 1 — Desert Sand Tan (Op Granby) + Chobham skirts + twin drums
            // =====================================================================
            TankModelId::UkChallenger1 => {
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 1.2, vhx * 2.0 - 1.6, 6.2, hull_lift + 0.8);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 5.0, vhx * 2.0 - 1.6, 6.2, hull_lift + 0.8);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, -vhy - 1.2, vhx * 2.0 - 1.6, 6.2, hull_lift + 0.8, 1.5, ink);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, vhy - 5.0, vhx * 2.0 - 1.6, 6.2, hull_lift + 0.8, 1.5, ink);

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.2, -vhy + 6.0),
                    (vhx + 1.2, vhy - 6.0),
                    (vhx - 5.0, vhy - 4.2),
                    (-vhx + 1.4, vhy - 4.2),
                    (-vhx + 0.6, vhy - 6.2),
                    (-vhx + 0.6, -vhy + 6.2),
                    (-vhx + 1.4, -vhy + 4.2),
                    (vhx - 5.0, -vhy + 4.2),
                ];
                draw_extruded_poly(window, &hull_poly);
                // Bright desert-sand sloped glacis bevel + driver periscope strip
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.5, -vhy + 6.0, 12.8, vhy * 2.0 - 12.0, hull_lift, palette.hull_top.opacity(0.55));
                self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.7, ink);
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.0, -3.8, 4.8, 7.6, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.0, -3.8, 4.8, 7.6, hull_lift, 1.0, ink);

                // Rear engine deck + twin armored desert fuel drums
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, -14.5, 16.0, 29.0, hull_lift, hex_hsla(0x131922, 0.86));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, -14.5, 16.0, 29.0, hull_lift, 1.1, ink);
                for &dy in &[-15.2, 4.2] {
                    self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 3.6, dy, 5.6, 11.0, hull_lift + 0.6, palette.hull_dark);
                    self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 3.6, dy, 5.6, 11.0, hull_lift + 0.6, 1.3, ink);
                }
            }

            // =====================================================================
            // 7. UK AJAX — Modern matte olive-sage angular Scout SV heavy IFV hull
            // =====================================================================
            TankModelId::UkAjax => {
                // Modular stealth-angled side armor skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 0.8, vhx * 2.0 - 2.0, 5.0, hull_lift + 0.9);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 4.2, vhx * 2.0 - 2.0, 5.0, hull_lift + 0.9);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, -vhy - 0.8, vhx * 2.0 - 2.0, 5.0, hull_lift + 0.9, 1.4, ink);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, vhy - 4.2, vhx * 2.0 - 2.0, 5.0, hull_lift + 0.9, 1.4, ink);

                // Faceted modern angular Ajax hull
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 2.6, -vhy + 7.2),
                    (vhx + 2.6, vhy - 7.2),
                    (vhx - 7.0, vhy - 3.4),
                    (-vhx + 2.0, vhy - 3.4),
                    (-vhx + 0.8, vhy - 5.6),
                    (-vhx + 0.8, -vhy + 5.6),
                    (-vhx + 2.0, -vhy + 3.4),
                    (vhx - 7.0, -vhy + 3.4),
                ];
                draw_extruded_poly(window, &hull_poly);
                // Crisp beveled upper deck edges + front-right powerpack grille
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.5, -vhy + 7.4, 15.0, vhy * 2.0 - 14.8, hull_lift, palette.hull_top.opacity(0.42));
                self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.6, ink);

                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.5, 2.2, 10.8, 10.6, hull_lift, hex_hsla(0x131922, 0.86));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.5, 2.2, 10.8, 10.6, hull_lift, 1.0, ink);
                // Rear scout bay roof hatch + acoustic sensor mast
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, -10.0, 12.5, 20.0, hull_lift, palette.hull_top.opacity(0.34));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, -10.0, 12.5, 20.0, hull_lift, 1.1, ink);
            }

            // =====================================================================
            // 8. UK CHALLENGER 3 — Dark Tactical Slate-Grey stealthy heavy hull
            // =====================================================================
            TankModelId::UkChallenger3 => {
                // Heavy modular slate-grey Dorchester side armor skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 1.5, vhx * 2.0 - 1.2, 6.6, hull_lift + 0.8);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 5.1, vhx * 2.0 - 1.2, 6.6, hull_lift + 0.8);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, -vhy - 1.5, vhx * 2.0 - 1.2, 6.6, hull_lift + 0.8, 1.5, ink);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, vhy - 5.1, vhx * 2.0 - 1.2, 6.6, hull_lift + 0.8, 1.5, ink);

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.8, -vhy + 5.6),
                    (vhx + 1.8, vhy - 5.6),
                    (vhx - 4.2, vhy - 4.0),
                    (-vhx + 1.2, vhy - 4.0),
                    (-vhx + 0.4, vhy - 6.2),
                    (-vhx + 0.4, -vhy + 6.2),
                    (-vhx + 1.2, -vhy + 4.0),
                    (vhx - 4.2, -vhy + 4.0),
                ];
                draw_extruded_poly(window, &hull_poly);
                // Clean metallic slate-grey glacis highlight
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.5, -vhy + 5.8, 13.0, vhy * 2.0 - 11.6, hull_lift, palette.hull_top.opacity(0.50));
                self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.7, ink);

                // Modern cooling deck + rear twin armored slate drums
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.2, -15.0, 16.5, 30.0, hull_lift, hex_hsla(0x11161d, 0.90));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.2, -15.0, 16.5, 30.0, hull_lift, 1.1, ink);
                for &dy in &[-15.6, 4.4] {
                    self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 3.6, dy, 5.4, 11.2, hull_lift + 0.6, palette.hull_dark);
                    self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 3.6, dy, 5.4, 11.2, hull_lift + 0.6, 1.3, ink);
                }
            }

            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_turret_uk(
        &self,
        window: &mut Window,
        tank: &TankSnapshot,
        palette: &TankPalette,
        _realistic_paint: bool,
        tc: f32,
        ts: f32,
        turret_lift: f32,
    ) {
        let ink = hex_hsla(0x0d1217, 0.96);
        let t_bevel = turret_lift + 2.2;
        let model = tank.tank_model;

        let draw_extruded_turret = |window: &mut Window, poly: &[(f32, f32)]| {
            self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, poly, t_bevel, palette.hull_dark);
            self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, poly, t_bevel, 1.5, ink);
            self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, poly, turret_lift, palette.turret);
        };

        match model {
            // =====================================================================
            // 1. UK CENTURION Mk.10 — Classic boxy British turret + rear & side bins
            // =====================================================================
            TankModelId::UkCenturionMk10 => {
                // Iconic square rear bustle stowage bin + flank stowage bins
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -25.8, -11.0, 7.2, 22.0, turret_lift + 0.4, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -25.8, -11.0, 7.2, 22.0, turret_lift + 0.4, 1.4, ink);
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -11.0, -18.5, 13.5, 3.6, turret_lift + 0.6, palette.hull_dark);
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -11.0, 14.9, 13.5, 3.6, turret_lift + 0.6, palette.hull_dark);

                let t_poly: [(f32, f32); 8] = [
                    (19.2, -8.5), (19.2, 8.5), (10.5, 16.0), (-14.2, 15.4),
                    (-19.0, 11.5), (-19.0, -11.5), (-14.2, -15.4), (10.5, -16.0),
                ];
                draw_extruded_turret(window, &t_poly);
                // Top bevel plate
                self.fill_rot_poly(
                    window, tank.x, tank.y, tank.turret_angle,
                    &[(16.5, -6.5), (16.5, 6.5), (8.5, 12.2), (-14.5, 11.6), (-14.5, -11.6), (8.5, -12.2)],
                    turret_lift, palette.hull_top.opacity(0.32),
                );
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, ink);

                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 5.6, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.0, -5.6, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.4 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.4 * self.zoom, (1.4 * self.zoom).max(1.0), palette.accent);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.5 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.5 * self.zoom, (1.2 * self.zoom).max(0.8), ink);
            }

            // =====================================================================
            // 2. UK CHIEFTAIN Mk.10 — Stillbrew arrowhead cheek blocks + left IR searchlight
            // =====================================================================
            TankModelId::UkChieftainMk10 => {
                // Left armored IR searchlight box + right flank stowage bin
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -1.5, -20.2, 10.5, 4.6, turret_lift + 0.4, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -1.5, -20.2, 10.5, 4.6, turret_lift + 0.4, 1.3, ink);
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -12.0, 15.4, 15.0, 4.2, turret_lift + 0.4, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -12.0, 15.4, 15.0, 4.2, turret_lift + 0.4, 1.3, ink);

                let t_poly: [(f32, f32); 8] = [
                    (23.8, -5.8), (23.8, 5.8), (11.2, 16.4), (-9.0, 16.6),
                    (-21.8, 12.2), (-21.8, -12.2), (-9.0, -16.6), (11.2, -16.4),
                ];
                draw_extruded_turret(window, &t_poly);
                // Iconic Stillbrew composite cheek armor blocks!
                let cheek_l = [(22.8, -5.6), (10.6, -15.8), (3.4, -14.0), (14.6, -5.2)];
                let cheek_r = [(22.8, 5.6), (10.6, 15.8), (3.4, 14.0), (14.6, 5.2)];
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &cheek_l, turret_lift, palette.hull_top.opacity(0.66));
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &cheek_r, turret_lift, palette.hull_top.opacity(0.66));
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &cheek_l, turret_lift, 1.2, ink);
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &cheek_r, turret_lift, 1.2, ink);
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, ink);

                let cup = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 5.2, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.5, -5.5, turret_lift);
                fill_screen_circle_quad(window, cup.x.into(), cup.y.into(), 6.0 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cup.x.into(), cup.y.into(), 6.0 * self.zoom, (1.4 * self.zoom).max(1.0), palette.accent);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.5 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.5 * self.zoom, (1.1 * self.zoom).max(0.8), ink);
            }

            // =====================================================================
            // 3. UK VICKERS MBT Mk.3 — Angular welded export turret + rear bustle bin
            // =====================================================================
            TankModelId::UkVickersMbtMk3 => {
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -24.5, -10.5, 6.2, 21.0, turret_lift + 0.4, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -24.5, -10.5, 6.2, 21.0, turret_lift + 0.4, 1.4, ink);

                let t_poly: [(f32, f32); 8] = [
                    (20.5, -6.8), (20.5, 6.8), (11.5, 15.6), (-12.5, 15.0),
                    (-18.8, 10.8), (-18.8, -10.8), (-12.5, -15.0), (11.5, -15.6),
                ];
                draw_extruded_turret(window, &t_poly);
                self.fill_rot_poly(
                    window, tank.x, tank.y, tank.turret_angle,
                    &[(19.5, -6.2), (11.0, -14.8), (4.5, -13.2), (13.0, -5.8)],
                    turret_lift, palette.hull_top.opacity(0.48),
                );
                self.fill_rot_poly(
                    window, tank.x, tank.y, tank.turret_angle,
                    &[(19.5, 6.2), (11.0, 14.8), (4.5, 13.2), (13.0, 5.8)],
                    turret_lift, palette.hull_top.opacity(0.48),
                );
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, ink);

                // Right-side gunner thermal sight box + hatches
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.5, 5.5, 5.8, 4.8, turret_lift, hex_hsla(0x111827, 0.94));
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 5.4, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, -5.4, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, (1.4 * self.zoom).max(0.9), palette.accent);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.4 * self.zoom, palette.hull_dark);
            }

            // =====================================================================
            // 4. UK FV510 WARRIOR — Compact Desert Sand 30mm RARDEN turret + MILAN ATGM pod
            // =====================================================================
            TankModelId::UkFv510Warrior => {
                let t_poly: [(f32, f32); 8] = [
                    (15.0, -5.5), (15.0, 5.5), (7.5, 12.6), (-11.8, 11.8),
                    (-14.8, 8.2), (-14.8, -8.2), (-11.8, -11.8), (7.5, -12.6),
                ];
                draw_extruded_turret(window, &t_poly);
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -11.0, -8.5, 16.0, 17.0, turret_lift, palette.hull_top.opacity(0.32));
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.5, ink);

                // Side-mounted MILAN / ATGM twin-tube launcher pod (right flank)
                let ready = tank.atgm_cooldown <= 0.05;
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -6.0, 11.4, 17.2, 7.4, turret_lift - 1.2, hex_hsla(0x1e293b, 0.98));
                self.stroke_rot_rect(
                    window, tank.x, tank.y, tank.turret_angle, -6.0, 11.4, 17.2, 7.4, turret_lift - 1.2, 1.3,
                    if ready { hex_hsla(0xf59e0b, 0.96) } else { hex_hsla(0x475569, 0.85) },
                );
                let tip_col = if ready { hex_hsla(0xfbbf24, 1.0) } else { hex_hsla(0x334155, 0.9) };
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 9.6, 12.4, 2.4, 2.1, turret_lift - 1.2, tip_col);
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 9.6, 15.6, 2.4, 2.1, turret_lift - 1.2, tip_col);

                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, -4.0, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 4.2 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 4.2 * self.zoom, (1.2 * self.zoom).max(0.8), palette.accent);
            }

            // =====================================================================
            // 5. UK CHALLENGER 2 — Massive Olive-Tan Dorchester wedge turret + TOGS
            // =====================================================================
            TankModelId::UkChallenger2 => {
                // Rear stowage basket
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -29.8, -13.5, 6.6, 27.0, turret_lift + 0.4, hex_hsla(0x1a2029, 0.94));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -29.8, -13.5, 6.6, 27.0, turret_lift + 0.4, 1.4, ink);

                let t_poly: [(f32, f32); 8] = [
                    (23.8, -7.4), (23.8, 7.4), (12.2, 19.6), (-19.5, 18.4),
                    (-23.8, 14.5), (-23.8, -14.5), (-19.5, -18.4), (12.2, -19.6),
                ];
                draw_extruded_turret(window, &t_poly);
                let cheek_l = [(22.8, -7.2), (12.0, -18.8), (2.5, -16.2), (14.5, -6.5)];
                let cheek_r = [(22.8, 7.2), (12.0, 18.8), (2.5, 16.2), (14.5, 6.5)];
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &cheek_l, turret_lift, palette.hull_top.opacity(0.55));
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &cheek_r, turret_lift, palette.hull_top.opacity(0.55));
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.7, ink);

                // TOGS armored thermal sight over mantlet + commander panoramic sight
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 14.5, -3.6, 6.2, 7.2, turret_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 14.5, -3.6, 6.2, 7.2, turret_lift, 1.1, ink);
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 6.8, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.5, -6.8, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.4 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.4 * self.zoom, (1.4 * self.zoom).max(0.9), palette.accent);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.6 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.6 * self.zoom, (1.1 * self.zoom).max(0.8), ink);
            }

            // =====================================================================
            // 6. UK CHALLENGER 1 — Desert Sand Tan wide Chobham turret + side TOGS box
            // =====================================================================
            TankModelId::UkChallenger1 => {
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -28.8, -13.0, 6.2, 26.0, turret_lift + 0.4, hex_hsla(0x1f252e, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -28.8, -13.0, 6.2, 26.0, turret_lift + 0.4, 1.4, ink);

                let t_poly: [(f32, f32); 8] = [
                    (22.8, -7.6), (22.8, 7.6), (11.5, 19.2), (-18.5, 18.0),
                    (-22.8, 14.0), (-22.8, -14.0), (-18.5, -18.0), (11.5, -19.2),
                ];
                draw_extruded_turret(window, &t_poly);
                self.fill_rot_poly(
                    window, tank.x, tank.y, tank.turret_angle,
                    &[(21.8, -7.2), (11.2, -18.4), (3.0, -16.0), (14.0, -6.5)],
                    turret_lift, palette.hull_top.opacity(0.60),
                );
                self.fill_rot_poly(
                    window, tank.x, tank.y, tank.turret_angle,
                    &[(21.8, 7.2), (11.2, 18.4), (3.0, 16.0), (14.0, 6.5)],
                    turret_lift, palette.hull_top.opacity(0.60),
                );
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.7, ink);

                // Signature Challenger 1 right-flank armored TOGS barbette box!
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 2.5, 15.8, 11.5, 5.2, turret_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 2.5, 15.8, 11.5, 5.2, turret_lift, 1.3, ink);
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 6.4, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.5, -6.4, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.2 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.2 * self.zoom, (1.4 * self.zoom).max(0.9), palette.accent);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.5 * self.zoom, palette.hull_dark);
            }

            // =====================================================================
            // 7. UK AJAX — Modern Matte Olive-Sage angular 40mm CTA turret + ATGM pod
            // =====================================================================
            TankModelId::UkAjax => {
                let t_poly: [(f32, f32); 8] = [
                    (17.5, -5.6), (17.5, 5.6), (8.2, 13.8), (-13.0, 12.8),
                    (-16.8, 8.8), (-16.8, -8.8), (-13.0, -12.8), (8.2, -13.8),
                ];
                draw_extruded_turret(window, &t_poly);
                self.fill_rot_poly(
                    window, tank.x, tank.y, tank.turret_angle,
                    &[(16.5, -5.2), (8.0, -13.0), (0.0, -11.5), (10.5, -4.8)],
                    turret_lift, palette.hull_top.opacity(0.52),
                );
                self.fill_rot_poly(
                    window, tank.x, tank.y, tank.turret_angle,
                    &[(16.5, 5.2), (8.0, 13.0), (0.0, 11.5), (10.5, 4.8)],
                    turret_lift, palette.hull_top.opacity(0.52),
                );
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, ink);

                // Side armored ATGM launcher pod (right flank)
                let ready = tank.atgm_cooldown <= 0.05;
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -6.0, 12.6, 17.5, 7.2, turret_lift - 1.2, hex_hsla(0x1e293b, 0.98));
                self.stroke_rot_rect(
                    window, tank.x, tank.y, tank.turret_angle, -6.0, 12.6, 17.5, 7.2, turret_lift - 1.2, 1.3,
                    if ready { hex_hsla(0xf59e0b, 0.96) } else { hex_hsla(0x475569, 0.85) },
                );
                let tip_col = if ready { hex_hsla(0xfbbf24, 1.0) } else { hex_hsla(0x334155, 0.9) };
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 9.8, 13.6, 2.4, 2.0, turret_lift - 1.2, tip_col);
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 9.8, 16.8, 2.4, 2.0, turret_lift - 1.2, tip_col);

                // Primary Orion panoramic thermal sight mast + hatch
                let mast = self.w2s_rot(tank.x, tank.y, tank.turret_angle, 4.5, -5.8, turret_lift);
                fill_screen_circle_quad(window, mast.x.into(), mast.y.into(), 3.4 * self.zoom, hex_hsla(0x0f172a, 0.96));
                stroke_screen_circle_quad(window, mast.x.into(), mast.y.into(), 3.4 * self.zoom, (1.1 * self.zoom).max(0.8), hex_hsla(0x38bdf8, 0.85));
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.5, 4.5, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 4.4 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 4.4 * self.zoom, (1.3 * self.zoom).max(0.8), palette.accent);
            }

            // =====================================================================
            // 8. UK CHALLENGER 3 — Dark Tactical Slate-Grey modern turret + Trophy APS!
            // =====================================================================
            TankModelId::UkChallenger3 => {
                // Rear armored bustle rack
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -31.0, -13.5, 6.8, 27.0, turret_lift + 0.4, hex_hsla(0x161b22, 0.96));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -31.0, -13.5, 6.8, 27.0, turret_lift + 0.4, 1.4, ink);

                // Sharp modern Challenger 3 stealthy angular turret
                let t_poly: [(f32, f32); 8] = [
                    (25.2, -7.0), (25.2, 7.0), (12.8, 19.8), (-20.5, 18.6),
                    (-24.6, 14.5), (-24.6, -14.5), (-20.5, -18.6), (12.8, -19.8),
                ];
                draw_extruded_turret(window, &t_poly);
                let cheek_l = [(24.2, -6.8), (12.6, -19.0), (3.5, -16.4), (16.0, -6.2)];
                let cheek_r = [(24.2, 6.8), (12.6, 19.0), (3.5, 16.4), (16.0, 6.2)];
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &cheek_l, turret_lift, palette.hull_top.opacity(0.62));
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &cheek_r, turret_lift, palette.hull_top.opacity(0.62));
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.7, ink);

                // Rear bustle blow-off ammo compartment panels
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -22.5, -13.5, 11.5, 27.0, turret_lift, palette.hull_top.opacity(0.32));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -22.5, -13.5, 11.5, 27.0, turret_lift, 1.1, ink);

                // Unmistakable Trophy Active Protection System (APS) twin flank radar & launcher pods!
                let mut aps = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut aps, tank.x, tank.y, tc, ts, 2.0, -21.0, 7.2, 3.2, turret_lift);
                self.push_rot_rect_to_builder(&mut aps, tank.x, tank.y, tc, ts, 2.0, 17.8, 7.2, 3.2, turret_lift);
                if let Ok(path) = aps.build() {
                    window.paint_path(path, hex_hsla(0x334155, 0.98));
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 2.0, -21.0, 7.2, 3.2, turret_lift, 1.2, ink);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 2.0, 17.8, 7.2, 3.2, turret_lift, 1.2, ink);

                // Dual modern digital panoramic sights + hatches
                let s1 = self.w2s_rot(tank.x, tank.y, tank.turret_angle, 7.5, 7.8, turret_lift);
                let s2 = self.w2s_rot(tank.x, tank.y, tank.turret_angle, 7.5, -7.8, turret_lift);
                fill_screen_circle_quad(window, s1.x.into(), s1.y.into(), 3.2 * self.zoom, hex_hsla(0x0f172a, 0.96));
                stroke_screen_circle_quad(window, s1.x.into(), s1.y.into(), 3.2 * self.zoom, (1.0 * self.zoom).max(0.8), hex_hsla(0x38bdf8, 0.85));
                fill_screen_circle_quad(window, s2.x.into(), s2.y.into(), 3.0 * self.zoom, hex_hsla(0x0f172a, 0.96));
                stroke_screen_circle_quad(window, s2.x.into(), s2.y.into(), 3.0 * self.zoom, (1.0 * self.zoom).max(0.8), hex_hsla(0x38bdf8, 0.85));

                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 6.8, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.5, -6.8, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.2 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.2 * self.zoom, (1.4 * self.zoom).max(0.9), palette.accent);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.6 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.6 * self.zoom, (1.1 * self.zoom).max(0.8), ink);
            }

            _ => {}
        }
    }
}
