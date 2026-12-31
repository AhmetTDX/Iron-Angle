use super::*;
use game_core::protocol::TankModelId;

impl Canvas25D {
    #[allow(clippy::too_many_arguments)]
    fn fill_rot_poly(
        &self,
        window: &mut Window,
        cx: f32,
        cy: f32,
        angle: f32,
        local_pts: &[(f32, f32)],
        y_lift: f32,
        color: Hsla,
    ) {
        let mut pts: Vec<Point<Pixels>> = Vec::with_capacity(local_pts.len());
        for &(lx, ly) in local_pts {
            pts.push(self.w2s_rot(cx, cy, angle, lx, ly, y_lift));
        }
        self.fill_poly(window, &pts, color);
    }

    #[allow(clippy::too_many_arguments)]
    fn stroke_rot_poly(
        &self,
        window: &mut Window,
        cx: f32,
        cy: f32,
        angle: f32,
        local_pts: &[(f32, f32)],
        y_lift: f32,
        width: f32,
        color: Hsla,
    ) {
        let mut pts: Vec<Point<Pixels>> = Vec::with_capacity(local_pts.len());
        for &(lx, ly) in local_pts {
            pts.push(self.w2s_rot(cx, cy, angle, lx, ly, y_lift));
        }
        self.stroke_poly(window, &pts, width, color);
    }

    fn wheeled_8x8_axle_xs(model: TankModelId) -> [f32; 4] {
        match model {
            // BTR-90 signature 2+2 axle layout with wider central side-door gap
            TankModelId::RuBtr90 => [-28.0, -13.0, 9.5, 24.5],
            // Pars IV 8x8 & Stryker M1134 balanced 4-axle 8x8 spacing
            _ => [-27.0, -9.5, 8.0, 25.5],
        }
    }

    /// Draws ground-level 8x8 off-road rubber tires, axles, tread lugs, sidewalls, hubs,
    /// and a narrow V-hull underbody for wheeled armored vehicles (NO steel tracks!).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_wheeled_8x8_chassis_25d(
        &self,
        window: &mut Window,
        tank: &TankSnapshot,
        palette: &TankPalette,
        vhx: f32,
        vhy: f32,
        hc: f32,
        hs: f32,
    ) {
        let axles = Self::wheeled_8x8_axle_xs(tank.tank_model);
        let tire_len = 12.2_f32;
        let tire_w = 6.6_f32;
        let left_y = -vhy - 2.8;
        let right_y = vhy - tire_w + 2.8;

        // 1. Cross-axles & suspension struts connecting left/right wheel hubs
        {
            let mut axle_pb = PathBuilder::fill();
            for &ax in &axles {
                self.push_rot_rect_to_builder(
                    &mut axle_pb,
                    tank.x,
                    tank.y,
                    hc,
                    hs,
                    ax - 1.8,
                    -vhy + 0.5,
                    3.6,
                    vhy * 2.0 - 1.0,
                    0.0,
                );
            }
            if let Ok(path) = axle_pb.build() {
                window.paint_path(path, hex_hsla(0x1b212b, 0.96));
            }
        }

        // 2. Narrow lower V-hull underbody belly (leaves open gaps between all 4 wheels per side)
        self.fill_rot_rect(
            window,
            tank.x,
            tank.y,
            tank.hull_angle,
            -vhx + 4.0,
            -vhy + 4.4,
            vhx * 2.0 - 8.0,
            vhy * 2.0 - 8.8,
            0.0,
            palette.hull_dark,
        );

        // 3. Individual rubber tire contact shadows
        {
            let mut sh_pb = PathBuilder::fill();
            for &ax in &axles {
                let x0 = ax - tire_len * 0.5;
                self.push_rot_rect_to_builder(&mut sh_pb, tank.x + 2.5, tank.y + 3.0, hc, hs, x0, left_y, tire_len, tire_w, 0.0);
                self.push_rot_rect_to_builder(&mut sh_pb, tank.x + 2.5, tank.y + 3.0, hc, hs, x0, right_y, tire_len, tire_w, 0.0);
            }
            if let Ok(path) = sh_pb.build() {
                window.paint_path(path, hex_hsla(0x000000, 0.42));
            }
        }

        // 4. 8 distinct chunky off-road rubber tires (beveled octagons so corners look rounded!)
        for &ax in &axles {
            let x0 = ax - tire_len * 0.5;
            let x1 = ax + tire_len * 0.5;
            for &ty0 in &[left_y, right_y] {
                let ty1 = ty0 + tire_w;
                let tire_poly: [(f32, f32); 8] = [
                    (x0 + 1.8, ty0),
                    (x1 - 1.8, ty0),
                    (x1, ty0 + 1.4),
                    (x1, ty1 - 1.4),
                    (x1 - 1.8, ty1),
                    (x0 + 1.8, ty1),
                    (x0, ty1 - 1.4),
                    (x0, ty0 + 1.4),
                ];
                self.fill_rot_poly(
                    window,
                    tank.x,
                    tank.y,
                    tank.hull_angle,
                    &tire_poly,
                    -0.8,
                    hex_hsla(0x12161d, 1.0),
                );
                self.stroke_rot_poly(
                    window,
                    tank.x,
                    tank.y,
                    tank.hull_angle,
                    &tire_poly,
                    -0.8,
                    1.0,
                    hex_hsla(0x05070a, 0.92),
                );
            }
        }

        // 5. Outer rubber sidewall highlight + chunky off-road tread lugs + central wheel hub caps
        {
            let mut sidewall_pb = PathBuilder::fill();
            let mut tread_pb = PathBuilder::fill();
            let mut hub_pb = PathBuilder::fill();
            for &ax in &axles {
                let x0 = ax - tire_len * 0.5;
                // Subtle outer rubber sidewall shoulder
                self.push_rot_rect_to_builder(&mut sidewall_pb, tank.x, tank.y, hc, hs, x0 + 1.6, left_y + 0.5, tire_len - 3.2, 1.6, -1.0);
                self.push_rot_rect_to_builder(&mut sidewall_pb, tank.x, tank.y, hc, hs, x0 + 1.6, right_y + tire_w - 2.1, tire_len - 3.2, 1.6, -1.0);
                // 3 chunky transverse off-road rubber tread blocks per tire
                for &dx in &[-3.6, 0.0, 3.6] {
                    self.push_rot_rect_to_builder(&mut tread_pb, tank.x, tank.y, hc, hs, ax + dx - 1.0, left_y + 2.0, 2.0, tire_w - 2.6, -1.0);
                    self.push_rot_rect_to_builder(&mut tread_pb, tank.x, tank.y, hc, hs, ax + dx - 1.0, right_y + 0.6, 2.0, tire_w - 2.6, -1.0);
                }
                // Metallic rim / hub axle cap on outer flank of each wheel
                self.push_rot_rect_to_builder(&mut hub_pb, tank.x, tank.y, hc, hs, ax - 1.7, left_y + 0.2, 3.4, 1.5, -1.1);
                self.push_rot_rect_to_builder(&mut hub_pb, tank.x, tank.y, hc, hs, ax - 1.7, right_y + tire_w - 1.7, 3.4, 1.5, -1.1);
            }
            if let Ok(path) = sidewall_pb.build() {
                window.paint_path(path, hex_hsla(0x28313e, 0.90));
            }
            if let Ok(path) = tread_pb.build() {
                window.paint_path(path, hex_hsla(0x364152, 0.86));
            }
            if let Ok(path) = hub_pb.build() {
                window.paint_path(path, hex_hsla(0x64748b, 0.92));
            }
        }
    }

    /// Draws authentic real-world top-down 2.5D upper hull geometry, side skirts, ERA blocks,
    /// camo patches, driver hatches, and engine decks for all 15 MBT families (30 tanks).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_tank_hull_25d(
        &self,
        window: &mut Window,
        tank: &TankSnapshot,
        style: TankVisualStyle,
        palette: &TankPalette,
        realistic_paint: bool,
        vhx: f32,
        vhy: f32,
        hc: f32,
        hs: f32,
        hull_lift: f32,
    ) {
        let model = tank.tank_model;
        let is_turkish = model.nation() == Nation::Turkey;

        // Helper for painting camo blotches on top of the hull when in realistic mode
        let paint_nato_3tone = |window: &mut Window, brown: Hsla, black: Hsla| {
            if !realistic_paint {
                return;
            }
            self.fill_rot_poly(
                window, tank.x, tank.y, tank.hull_angle,
                &[(6.0, -16.0), (26.0, -14.0), (22.0, 2.0), (4.0, -3.0)],
                hull_lift, brown,
            );
            self.fill_rot_poly(
                window, tank.x, tank.y, tank.hull_angle,
                &[(-28.0, 3.0), (-8.0, 1.0), (-5.0, 16.0), (-29.0, 15.0)],
                hull_lift, brown,
            );
            self.fill_rot_poly(
                window, tank.x, tank.y, tank.hull_angle,
                &[(-12.0, -16.0), (5.0, -15.0), (1.0, 7.0), (-15.0, 3.0)],
                hull_lift, black,
            );
            self.fill_rot_poly(
                window, tank.x, tank.y, tank.hull_angle,
                &[(16.0, 4.0), (31.0, 6.0), (27.0, 16.0), (13.0, 15.0)],
                hull_lift, black,
            );
        };

        let paint_tsk_camo = |window: &mut Window| {
            paint_nato_3tone(
                window,
                hex_hsla(0x7c6a48, 0.78), // Anatolian Earth Tan
                hex_hsla(0x1f241c, 0.72), // Charcoal Olive
            );
        };

        match style {
            // =====================================================================
            // 1. M48A5 PATTON / M48A5T2 — Cast boat-shaped oval bow, exposed tracks
            // =====================================================================
            TankVisualStyle::M48Patton => {
                // Exposed fenders with stowage boxes
                let mut fender_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut fender_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, -vhy + 1.0, vhx * 1.60, 5.2, hull_lift + 1.4);
                self.push_rot_rect_to_builder(&mut fender_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, vhy - 6.2, vhx * 1.60, 5.2, hull_lift + 1.4);
                if let Ok(path) = fender_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                // Cast M48 strongly rounded boat-nose hull
                let hull_poly: [(f32, f32); 10] = [
                    (vhx + 1.0, -7.5),
                    (vhx + 1.0, 7.5),
                    (vhx - 5.5, vhy - 7.0),
                    (vhx - 14.0, vhy - 5.4),
                    (-vhx + 3.0, vhy - 5.4),
                    (-vhx + 1.0, vhy - 8.5),
                    (-vhx + 1.0, -vhy + 8.5),
                    (-vhx + 3.0, -vhy + 5.4),
                    (vhx - 14.0, -vhy + 5.4),
                    (vhx - 5.5, -vhy + 7.0),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, palette.hull_main);
                if is_turkish {
                    paint_tsk_camo(window);
                } else {
                    paint_nato_3tone(window, hex_hsla(0x523f2a, 0.72), hex_hsla(0x1c201b, 0.68));
                }
                self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.4, hex_hsla(0x0f172a, 0.85));
                // Cast glacis highlight & central driver hatch
                self.fill_rot_poly(
                    window, tank.x, tank.y, tank.hull_angle,
                    &[(vhx - 1.0, -7.0), (vhx - 1.0, 7.0), (vhx - 13.0, 12.5), (vhx - 13.0, -12.5)],
                    hull_lift, palette.hull_top.opacity(0.45),
                );
                let drv = self.w2s_rot(tank.x, tank.y, tank.hull_angle, vhx - 14.5, 0.0, hull_lift);
                fill_screen_circle_quad(window, drv.x.into(), drv.y.into(), 3.6 * self.zoom, palette.hull_dark);
                // 6-panel twin rear engine deck louvers
                let mut deck_pb = PathBuilder::fill();
                for &dx in &[-vhx + 4.5, -vhx + 11.5, -vhx + 18.5] {
                    self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, dx, -13.5, 5.4, 11.5, hull_lift);
                    self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, dx, 2.0, 5.4, 11.5, hull_lift);
                }
                if let Ok(path) = deck_pb.build() {
                    window.paint_path(path, hex_hsla(0x111827, 0.84));
                }
            }

            // =====================================================================
            // 2. M60A1 AOS / M60A3 TTS — Flat sloped glacis, fender boxes, twin louvers
            // =====================================================================
            TankVisualStyle::M60Patton => {
                let mut fender_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut fender_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, -vhy + 0.8, vhx * 1.72, 5.4, hull_lift + 1.5);
                self.push_rot_rect_to_builder(&mut fender_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, vhy - 6.2, vhx * 1.72, 5.4, hull_lift + 1.5);
                if let Ok(path) = fender_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                // Straight-edged M60 sloped glacis (distinct from M48 oval nose)
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 0.5, -vhy + 7.2),
                    (vhx + 0.5, vhy - 7.2),
                    (vhx - 6.0, vhy - 5.2),
                    (-vhx + 2.5, vhy - 5.2),
                    (-vhx + 1.0, vhy - 8.0),
                    (-vhx + 1.0, -vhy + 8.0),
                    (-vhx + 2.5, -vhy + 5.2),
                    (vhx - 6.0, -vhy + 5.2),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, palette.hull_main);
                if is_turkish {
                    paint_tsk_camo(window);
                } else {
                    paint_nato_3tone(window, hex_hsla(0x523f2a, 0.72), hex_hsla(0x1c201b, 0.68));
                }
                self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.4, hex_hsla(0x0f172a, 0.85));
                // Flat sloped front glacis plate highlight
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 13.0, -vhy + 7.4, 12.0, vhy * 2.0 - 14.8, hull_lift, palette.hull_top.opacity(0.45));
                // Central driver hatch + 3 periscopes
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.5, -3.5, 6.0, 7.0, hull_lift, palette.hull_dark);
                // 6-panel engine deck louvers
                let mut deck_pb = PathBuilder::fill();
                for &dx in &[-vhx + 4.5, -vhx + 11.5, -vhx + 18.5] {
                    self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, dx, -13.5, 5.4, 11.5, hull_lift);
                    self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, dx, 2.0, 5.4, 11.5, hull_lift);
                }
                if let Ok(path) = deck_pb.build() {
                    window.paint_path(path, hex_hsla(0x111827, 0.84));
                }
            }

            // =====================================================================
            // 3. TR M60TM (Sabra Mk.II / Firat) — Heavy modular skirts + composite glacis
            // =====================================================================
            TankVisualStyle::M60TmSabra => {
                // Full-length modular ballistic side skirts (6 heavy panels)
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 0.8, vhx * 2.0 - 2.0, 5.6, hull_lift + 1.0);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 4.8, vhx * 2.0 - 2.0, 5.6, hull_lift + 1.0);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 2.0, -vhy + 4.2, vhx * 2.0 - 3.0, vhy * 2.0 - 8.4, hull_lift, palette.hull_main);
                paint_tsk_camo(window);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 2.0, -vhy + 4.2, vhx * 2.0 - 3.0, vhy * 2.0 - 8.4, hull_lift, 1.4, hex_hsla(0x0f172a, 0.88));
                // Bolt-on modular composite front glacis armor pack (Sabra signature!)
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 13.0, -vhy + 5.8, 12.2, vhy * 2.0 - 11.6, hull_lift, palette.hull_top.opacity(0.68));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 13.0, -vhy + 5.8, 12.2, vhy * 2.0 - 11.6, hull_lift, 1.2, hex_hsla(0x0f172a, 0.72));
                // Skirt seam dividers
                let mut seam = PathBuilder::stroke(px((1.1 * self.zoom).max(0.8)));
                for i in 1..6 {
                    let sx = -vhx + 1.0 + (vhx * 2.0 - 2.0) * (i as f32 / 6.0);
                    seam.move_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, sx, -vhy - 0.8, hull_lift + 1.0));
                    seam.line_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, sx, -vhy + 4.8, hull_lift + 1.0));
                    seam.move_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, sx, vhy - 4.8, hull_lift + 1.0));
                    seam.line_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, sx, vhy + 0.8, hull_lift + 1.0));
                }
                if let Ok(path) = seam.build() {
                    window.paint_path(path, hex_hsla(0x0f172a, 0.7));
                }
                // Rear engine grilles
                let mut deck_pb = PathBuilder::fill();
                for &dx in &[-vhx + 5.0, -vhx + 13.0] {
                    self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, dx, -14.0, 6.2, 12.0, hull_lift);
                    self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, dx, 2.0, 6.2, 12.0, hull_lift);
                }
                if let Ok(path) = deck_pb.build() {
                    window.paint_path(path, hex_hsla(0x111827, 0.85));
                }
            }

            // =====================================================================
            // 4. US ABRAMS (M1A1 SA / M1A1 Abrams / M1A2 SEPv3) — Wide slab hull + turbine
            // =====================================================================
            TankVisualStyle::Abrams => {
                let is_sepv3 = model == TankModelId::UsM1A2Sepv3;
                let is_nato_woodland = model == TankModelId::UsM1A1Abrams;
                // Wide 7-panel heavy ballistic side skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 1.0, vhx * 2.0 - 1.5, 5.4, hull_lift + 0.8);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 4.4, vhx * 2.0 - 1.5, 5.4, hull_lift + 0.8);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                // TUSK / ARAT reactive armor tiles along sides on M1A2 SEPv3
                if is_sepv3 {
                    let mut era_pb = PathBuilder::fill();
                    for i in 0..6 {
                        let ex = -vhx + 12.0 + i as f32 * 8.5;
                        self.push_rot_rect_to_builder(&mut era_pb, tank.x, tank.y, hc, hs, ex, -vhy - 2.0, 6.8, 2.4, hull_lift + 0.5);
                        self.push_rot_rect_to_builder(&mut era_pb, tank.x, tank.y, hc, hs, ex, vhy - 0.4, 6.8, 2.4, hull_lift + 0.5);
                    }
                    if let Ok(path) = era_pb.build() {
                        window.paint_path(path, palette.hull_top);
                    }
                }
                // Wide angular Abrams upper hull
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.5, -vhy + 5.2),
                    (vhx + 1.5, vhy - 5.2),
                    (vhx - 4.5, vhy - 3.8),
                    (-vhx + 1.5, vhy - 3.8),
                    (-vhx + 0.5, vhy - 6.0),
                    (-vhx + 0.5, -vhy + 6.0),
                    (-vhx + 1.5, -vhy + 3.8),
                    (vhx - 4.5, -vhy + 3.8),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, palette.hull_main);
                if is_nato_woodland {
                    paint_nato_3tone(window, hex_hsla(0x523f2a, 0.72), hex_hsla(0x1b201b, 0.68));
                }
                self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.4, hex_hsla(0x0f172a, 0.88));
                // Steep flat Abrams glacis + central forward driver hatch
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.5, -vhy + 5.8, 14.5, vhy * 2.0 - 11.6, hull_lift, palette.hull_top.opacity(0.42));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.5, -4.2, 6.2, 8.4, hull_lift, palette.hull_dark);
                // Iconic wide AGT1500 gas-turbine rear engine deck louvers
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 3.0, -vhy + 6.5, 19.5, vhy * 2.0 - 13.0, hull_lift, hex_hsla(0x111827, 0.86));
                let mut louver = PathBuilder::stroke(px((1.2 * self.zoom).max(0.8)));
                for i in 0..6 {
                    let lx = -vhx + 5.0 + i as f32 * 3.1;
                    louver.move_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, lx, -vhy + 7.2, hull_lift));
                    louver.line_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, lx, vhy - 7.2, hull_lift));
                }
                if let Ok(path) = louver.build() {
                    window.paint_path(path, hex_hsla(0x94a3b8, 0.32));
                }
            }

            // =====================================================================
            // 5. SOVIET EARLY (T-55AM / T-62M) — BDD glacis block, right fuel cells, drums
            // =====================================================================
            TankVisualStyle::SovietEarly => {
                // Exposed Soviet fenders + right-side external fuel cells
                let mut fender_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut fender_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, -vhy + 1.2, vhx * 1.65, 4.4, hull_lift + 1.5);
                self.push_rot_rect_to_builder(&mut fender_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, vhy - 5.6, vhx * 1.65, 4.4, hull_lift + 1.5);
                if let Ok(path) = fender_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 2.0, -vhy + 4.8, vhx * 2.0 - 3.0, vhy * 2.0 - 9.6, hull_lift, palette.hull_main);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 2.0, -vhy + 4.8, vhx * 2.0 - 3.0, vhy * 2.0 - 9.6, hull_lift, 1.4, hex_hsla(0x0f172a, 0.88));
                // Iconic BDD composite applique glacis block (T-55AM / T-62M!)
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.5, -vhy + 6.5, 10.5, vhy * 2.0 - 13.0, hull_lift, palette.hull_top.opacity(0.68));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.5, -vhy + 6.5, 10.5, vhy * 2.0 - 13.0, hull_lift, 1.2, hex_hsla(0x0f172a, 0.72));
                // Left-offset Soviet driver hatch
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 17.0, -10.5, 5.2, 5.2, hull_lift, palette.hull_dark);
                // Transverse engine radiator screen
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 7.0, -13.5, 12.0, 27.0, hull_lift, hex_hsla(0x111827, 0.84));
                // Twin 200L rear fuel drums + wooden unditching log
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 2.6, -14.0, 5.4, 11.2, hull_lift + 0.5, palette.hull_dark);
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 2.6, 2.8, 5.4, 11.2, hull_lift + 0.5, palette.hull_dark);
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 5.2, -15.5, 2.4, 31.0, hull_lift + 1.2, hex_hsla(0x785233, 0.94));
            }

            // =====================================================================
            // 6. T-72A/B & T-72B3M — Rubber skirts (+ Relikt ERA bags on B3M), drums, log
            // =====================================================================
            TankVisualStyle::T72Series => {
                let is_b3m = model == TankModelId::RuT72B3M;
                let mut flap_pb = PathBuilder::fill();
                for i in 0..4 {
                    let fx = -vhx + 4.0 + i as f32 * 16.5;
                    self.push_rot_rect_to_builder(&mut flap_pb, tank.x, tank.y, hc, hs, fx, -vhy - 0.6, 15.2, 4.4, hull_lift + 1.4);
                    self.push_rot_rect_to_builder(&mut flap_pb, tank.x, tank.y, hc, hs, fx, vhy - 3.8, 15.2, 4.4, hull_lift + 1.4);
                }
                if let Ok(path) = flap_pb.build() {
                    window.paint_path(path, hex_hsla(0x1c2220, 0.96));
                }
                // Relikt ERA soft-bag modules on T-72B3M sides!
                if is_b3m {
                    let mut bag_pb = PathBuilder::fill();
                    for i in 0..5 {
                        let bx = -vhx + 10.0 + i as f32 * 10.2;
                        self.push_rot_rect_to_builder(&mut bag_pb, tank.x, tank.y, hc, hs, bx, -vhy - 2.2, 8.6, 2.6, hull_lift + 0.4);
                        self.push_rot_rect_to_builder(&mut bag_pb, tank.x, tank.y, hc, hs, bx, vhy - 0.4, 8.6, 2.6, hull_lift + 0.4);
                    }
                    if let Ok(path) = bag_pb.build() {
                        window.paint_path(path, palette.hull_top);
                    }
                }
                let hull_poly: [(f32, f32); 8] = [
                    (vhx, -vhy + 6.5), (vhx, vhy - 6.5), (vhx - 6.0, vhy - 4.0),
                    (-vhx + 2.0, vhy - 4.0), (-vhx + 1.0, vhy - 6.5), (-vhx + 1.0, -vhy + 6.5),
                    (-vhx + 2.0, -vhy + 4.0), (vhx - 6.0, -vhy + 4.0),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, palette.hull_main);
                self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.4, hex_hsla(0x0f172a, 0.88));
                // Glacis + V splash guard + ERA bricks (Kontakt-1 on A/B, bigger Kontakt-5 on B3M)
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.0, -vhy + 6.5, 13.0, vhy * 2.0 - 13.0, hull_lift, palette.hull_top.opacity(0.45));
                let mut era_pb = PathBuilder::fill();
                let brick_count = if is_b3m { 4 } else { 5 };
                let brick_w = if is_b3m { 5.8 } else { 4.4 };
                for i in 0..brick_count {
                    let ey = -11.5 + i as f32 * (23.0 / brick_count as f32);
                    self.push_rot_rect_to_builder(&mut era_pb, tank.x, tank.y, hc, hs, vhx - 7.8, ey, 4.6, brick_w, hull_lift);
                }
                if let Ok(path) = era_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                // Transverse radiator + twin 200L fuel drums + unditching log
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 7.0, -14.0, 12.5, 28.0, hull_lift, hex_hsla(0x111827, 0.85));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 2.8, -14.2, 5.6, 11.4, hull_lift + 0.5, palette.hull_dark);
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 2.8, 2.8, 5.6, 11.4, hull_lift + 0.5, palette.hull_dark);
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 5.4, -16.0, 2.4, 32.0, hull_lift + 1.2, hex_hsla(0x785233, 0.94));
            }

            // =====================================================================
            // 7. RU T-80U — Kontakt-5 glacis, front rubber flaps, GTD-1250 turbine deck
            // =====================================================================
            TankVisualStyle::T80U => {
                // Rubber side skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, -vhy - 0.5, vhx * 2.0 - 3.5, 4.6, hull_lift + 1.2);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, vhy - 4.1, vhx * 2.0 - 3.5, 4.6, hull_lift + 1.2);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, hex_hsla(0x1c2420, 0.95));
                }
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.5, -vhy + 4.2, vhx * 2.0 - 2.0, vhy * 2.0 - 8.4, hull_lift, palette.hull_main);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.5, -vhy + 4.2, vhx * 2.0 - 2.0, vhy * 2.0 - 8.4, hull_lift, 1.4, hex_hsla(0x0f172a, 0.88));
                // Heavy Kontakt-5 double-row glacis ERA
                let mut k5 = PathBuilder::fill();
                for i in 0..4 {
                    let ey = -12.0 + i as f32 * 6.2;
                    self.push_rot_rect_to_builder(&mut k5, tank.x, tank.y, hc, hs, vhx - 9.5, ey, 7.5, 5.2, hull_lift);
                }
                if let Ok(path) = k5.build() {
                    window.paint_path(path, palette.hull_top.opacity(0.72));
                }
                // Distinctive T-80U rear GTD-1250 gas turbine exhaust + twin drums
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 3.0, -14.5, 16.5, 29.0, hull_lift, hex_hsla(0x0f172a, 0.88));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 2.5, -13.5, 5.2, 10.5, hull_lift + 0.5, palette.hull_dark);
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 2.5, 3.0, 5.2, 10.5, hull_lift + 0.5, palette.hull_dark);
            }

            // =====================================================================
            // 8. RU T-90M PRORYV — Full Relikt ERA skirts + rear slat cage + modern deck
            // =====================================================================
            TankVisualStyle::T90MProryv => {
                // Full-length Relikt armored side skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 1.4, vhx * 2.0 - 1.5, 5.8, hull_lift + 0.8);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 4.4, vhx * 2.0 - 1.5, 5.8, hull_lift + 0.8);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.5, -vhy + 4.2, vhx * 2.0 - 2.0, vhy * 2.0 - 8.4, hull_lift, palette.hull_main);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.5, -vhy + 4.2, vhx * 2.0 - 2.0, vhy * 2.0 - 8.4, hull_lift, 1.4, hex_hsla(0x0f172a, 0.90));
                // Heavy Relikt glacis blocks
                let mut relikt = PathBuilder::fill();
                for i in 0..4 {
                    let ey = -12.5 + i as f32 * 6.5;
                    self.push_rot_rect_to_builder(&mut relikt, tank.x, tank.y, hc, hs, vhx - 10.0, ey, 8.2, 5.6, hull_lift);
                }
                if let Ok(path) = relikt.build() {
                    window.paint_path(path, palette.hull_top.opacity(0.75));
                }
                // Engine deck + iconic T-90M rear slat/cage bar armor!
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.5, -14.5, 14.0, 29.0, hull_lift, hex_hsla(0x111827, 0.86));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 4.2, -vhy + 2.0, 4.5, vhy * 2.0 - 4.0, hull_lift + 0.4, 1.3, hex_hsla(0x64748b, 0.88));
                let mut slat = PathBuilder::stroke(px((1.0 * self.zoom).max(0.7)));
                for i in 0..7 {
                    let sy = -vhy + 4.0 + i as f32 * ((vhy * 2.0 - 8.0) / 6.0);
                    slat.move_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, -vhx - 4.2, sy, hull_lift + 0.4));
                    slat.line_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, -vhx + 0.5, sy, hull_lift + 0.4));
                }
                if let Ok(path) = slat.build() {
                    window.paint_path(path, hex_hsla(0x94a3b8, 0.65));
                }
            }

            // =====================================================================
            // 9. LEOPARD 1 (1A1 / 1A3 / 1A5) — 7-panel NATO skirts, twin circular fans
            // =====================================================================
            TankVisualStyle::Leopard1 => {
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.5, -vhy - 0.5, vhx * 2.0 - 3.0, 4.8, hull_lift + 1.2);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.5, vhy - 4.3, vhx * 2.0 - 3.0, 4.8, hull_lift + 1.2);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.0, -vhy + 5.8), (vhx + 1.0, vhy - 5.8), (vhx - 5.0, vhy - 4.0),
                    (-vhx + 2.0, vhy - 4.0), (-vhx + 1.0, vhy - 6.0), (-vhx + 1.0, -vhy + 6.0),
                    (-vhx + 2.0, -vhy + 4.0), (vhx - 5.0, -vhy + 4.0),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, palette.hull_main);
                if is_turkish {
                    paint_tsk_camo(window);
                } else {
                    paint_nato_3tone(window, hex_hsla(0x523b28, 0.78), hex_hsla(0x161918, 0.78));
                }
                self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.4, hex_hsla(0x0f172a, 0.88));
                // Right-offset driver hatch + twin circular rear cooling fans
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.0, 4.0, 5.5, 5.8, hull_lift, palette.hull_dark);
                let fan_l = self.w2s_rot(tank.x, tank.y, tank.hull_angle, -vhx + 13.5, -6.8, hull_lift);
                let fan_r = self.w2s_rot(tank.x, tank.y, tank.hull_angle, -vhx + 13.5, 6.8, hull_lift);
                fill_screen_circle_quad(window, fan_l.x.into(), fan_l.y.into(), 5.4 * self.zoom, hex_hsla(0x111827, 0.88));
                fill_screen_circle_quad(window, fan_r.x.into(), fan_r.y.into(), 5.4 * self.zoom, hex_hsla(0x111827, 0.88));
            }

            // =====================================================================
            // 10 & 11. LEOPARD 2 (2A4 / 2A5 / 2A7+) — Wide composite skirts + huge MTU fans
            // =====================================================================
            TankVisualStyle::Leopard2A4 | TankVisualStyle::Leopard2Arrow => {
                let is_2a7 = model == TankModelId::DeLeopard2A7Plus;
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 1.0, vhx * 2.0 - 1.5, 5.6, hull_lift + 0.8);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 4.6, vhx * 2.0 - 1.5, 5.6, hull_lift + 0.8);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.5, -vhy + 4.2, vhx * 2.0 - 2.0, vhy * 2.0 - 8.4, hull_lift, palette.hull_main);
                if is_turkish {
                    paint_tsk_camo(window);
                } else {
                    paint_nato_3tone(window, hex_hsla(0x523b28, 0.78), hex_hsla(0x161918, 0.78));
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.5, -vhy + 4.2, vhx * 2.0 - 2.0, vhy * 2.0 - 8.4, hull_lift, 1.4, hex_hsla(0x0f172a, 0.88));
                // Heavy add-on front glacis armor module on Leopard 2A7+
                if is_2a7 {
                    self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.5, -vhy + 5.2, 12.0, vhy * 2.0 - 10.4, hull_lift, palette.hull_top.opacity(0.62));
                    self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.5, -vhy + 5.2, 12.0, vhy * 2.0 - 10.4, hull_lift, 1.1, hex_hsla(0x0f172a, 0.72));
                }
                // Right-front driver hatch + massive dual circular MTU cooling fan grilles
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.5, 5.2, 5.8, 6.2, hull_lift, palette.hull_dark);
                let fan_l = self.w2s_rot(tank.x, tank.y, tank.hull_angle, -vhx + 15.0, -7.8, hull_lift);
                let fan_r = self.w2s_rot(tank.x, tank.y, tank.hull_angle, -vhx + 15.0, 7.8, hull_lift);
                fill_screen_circle_quad(window, fan_l.x.into(), fan_l.y.into(), 6.4 * self.zoom, hex_hsla(0x111827, 0.90));
                fill_screen_circle_quad(window, fan_r.x.into(), fan_r.y.into(), 6.4 * self.zoom, hex_hsla(0x111827, 0.90));
                stroke_screen_circle_quad(window, fan_l.x.into(), fan_l.y.into(), 6.4 * self.zoom, (1.1 * self.zoom).max(0.8), hex_hsla(0x64748b, 0.65));
                stroke_screen_circle_quad(window, fan_r.x.into(), fan_r.y.into(), 6.4 * self.zoom, (1.1 * self.zoom).max(0.8), hex_hsla(0x64748b, 0.65));
                // Rear horizontal louver deck
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 3.0, -14.0, 5.2, 28.0, hull_lift, hex_hsla(0x111827, 0.84));
            }

            // =====================================================================
            // 12. TR ALTAY — Sleek Turkish 3.5-Gen MBT hull, modular skirts, slat rear
            // =====================================================================
            TankVisualStyle::Altay => {
                // Heavy segmented modular composite side skirts (front thick + rear slat)
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, -vhy - 1.2, vhx * 2.0 - 2.0, 5.8, hull_lift + 0.8);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, vhy - 4.6, vhx * 2.0 - 2.0, 5.8, hull_lift + 0.8);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 2.0, -vhy + 6.0), (vhx + 2.0, vhy - 6.0), (vhx - 4.5, vhy - 4.0),
                    (-vhx + 1.5, vhy - 4.0), (-vhx + 0.5, vhy - 6.5), (-vhx + 0.5, -vhy + 6.5),
                    (-vhx + 1.5, -vhy + 4.0), (vhx - 4.5, -vhy + 4.0),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, palette.hull_main);
                paint_tsk_camo(window);
                self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.4, hex_hsla(0x0f172a, 0.90));
                // Composite sloped glacis + central-left driver hatch
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.0, -vhy + 6.2, 13.5, vhy * 2.0 - 12.4, hull_lift, palette.hull_top.opacity(0.48));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.5, -8.5, 5.8, 6.0, hull_lift, palette.hull_dark);
                // Split modern powerpack cooling deck (3 longitudinal bays)
                let mut deck_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, -vhx + 4.5, -14.5, 16.0, 8.2, hull_lift);
                self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, -vhx + 4.5, -4.0, 16.0, 8.0, hull_lift);
                self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, -vhx + 4.5, 6.3, 16.0, 8.2, hull_lift);
                if let Ok(path) = deck_pb.build() {
                    window.paint_path(path, hex_hsla(0x111827, 0.86));
                }
            }

            // =====================================================================
            // 13 & 14. UK CENTURION / VICKERS / CHIEFTAIN — Heavy Bazooka skirts, BAOR camo
            // =====================================================================
            TankVisualStyle::CenturionVickers | TankVisualStyle::Chieftain => {
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 1.0, vhx * 2.0 - 2.0, 5.8, hull_lift + 0.8);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 4.8, vhx * 2.0 - 2.0, 5.8, hull_lift + 0.8);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.5, -vhy + 4.4, vhx * 2.0 - 2.5, vhy * 2.0 - 8.8, hull_lift, palette.hull_main);
                if realistic_paint {
                    let baor_black = hex_hsla(0x1b1d1a, 0.80);
                    self.fill_rot_poly(window, tank.x, tank.y, tank.hull_angle, &[(5.0, -17.0), (26.0, -15.0), (22.0, 4.0), (2.0, -2.0)], hull_lift, baor_black);
                    self.fill_rot_poly(window, tank.x, tank.y, tank.hull_angle, &[(-27.0, 2.0), (-6.0, -1.0), (-4.0, 17.0), (-28.0, 16.0)], hull_lift, baor_black);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.5, -vhy + 4.4, vhx * 2.0 - 2.5, vhy * 2.0 - 8.8, hull_lift, 1.4, hex_hsla(0x0f172a, 0.88));
                // Triple longitudinal rear engine louvres
                let mut deck_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, -vhx + 5.5, -14.0, 16.5, 7.6, hull_lift);
                self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, -vhx + 5.5, -3.8, 16.5, 7.6, hull_lift);
                self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, -vhx + 5.5, 6.4, 16.5, 7.6, hull_lift);
                if let Ok(path) = deck_pb.build() {
                    window.paint_path(path, hex_hsla(0x111827, 0.84));
                }
            }

            // =====================================================================
            // 15. UK CHALLENGER (1 / 2 / 3) — Thick Dorchester side blocks + twin rear drums
            // =====================================================================
            TankVisualStyle::Challenger => {
                // Thick Dorchester armored side skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 1.4, vhx * 2.0 - 1.5, 6.4, hull_lift + 0.6);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 5.0, vhx * 2.0 - 1.5, 6.4, hull_lift + 0.6);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.5, -vhy + 4.4, vhx * 2.0 - 2.0, vhy * 2.0 - 8.8, hull_lift, palette.hull_main);
                if realistic_paint && model == TankModelId::UkChallenger1 {
                    let baor_black = hex_hsla(0x1b1d1a, 0.78);
                    self.fill_rot_poly(window, tank.x, tank.y, tank.hull_angle, &[(4.0, -17.0), (25.0, -14.0), (20.0, 5.0), (1.0, -3.0)], hull_lift, baor_black);
                    self.fill_rot_poly(window, tank.x, tank.y, tank.hull_angle, &[(-27.0, 1.0), (-5.0, -2.0), (-4.0, 17.0), (-28.0, 16.0)], hull_lift, baor_black);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.5, -vhy + 4.4, vhx * 2.0 - 2.0, vhy * 2.0 - 8.8, hull_lift, 1.4, hex_hsla(0x0f172a, 0.90));
                // Heavy lower-front Dorchester applique block
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 11.5, -vhy + 5.6, 11.5, vhy * 2.0 - 11.2, hull_lift, palette.hull_top.opacity(0.55));
                // Rear engine grilles + signature Challenger twin armored rear fuel drums!
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, -14.5, 16.5, 29.0, hull_lift, hex_hsla(0x111827, 0.85));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 3.6, -15.5, 5.6, 11.2, hull_lift + 0.5, palette.hull_dark);
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 3.6, 4.3, 5.6, 11.2, hull_lift + 0.5, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 3.6, -15.5, 5.6, 11.2, hull_lift + 0.5, 1.1, hex_hsla(0x0f172a, 0.85));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 3.6, 4.3, 5.6, 11.2, hull_lift + 0.5, 1.1, hex_hsla(0x0f172a, 0.85));
            }

            // =====================================================================
            // 16. LIGHT IFV (TRACKED) — ACV-15, BMP-2M, Bradley, Marder, Wiesel, Warrior, Ajax
            // =====================================================================
            TankVisualStyle::LightIfvTracked => {
                // Sleek sloped IFV side skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.5, -vhy - 0.5, vhx * 2.0 - 3.0, 4.5, hull_lift + 0.6);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.5, vhy - 4.0, vhx * 2.0 - 3.0, 4.5, hull_lift + 0.6);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                // Sloped front glacis IFV hull body
                let hull_poly: [(f32, f32); 6] = [
                    (vhx + 1.5, -vhy + 7.5),
                    (vhx + 1.5, vhy - 7.5),
                    (vhx - 7.5, vhy - 3.6),
                    (-vhx + 1.5, vhy - 3.6),
                    (-vhx + 1.5, -vhy + 3.6),
                    (vhx - 7.5, -vhy + 3.6),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, palette.hull_main);
                self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.3, hex_hsla(0x0f172a, 0.90));
                // Front engine grille (IFVs have front-mounted engines!)
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.0, -3.0, 9.5, 11.0, hull_lift, hex_hsla(0x111827, 0.82));
                // Rear troop compartment roof hatches
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, -10.5, 11.5, 9.0, hull_lift, palette.hull_top.opacity(0.45));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, 1.5, 11.5, 9.0, hull_lift, palette.hull_top.opacity(0.45));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, -10.5, 11.5, 9.0, hull_lift, 1.0, hex_hsla(0x0f172a, 0.72));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, 1.5, 11.5, 9.0, hull_lift, 1.0, hex_hsla(0x0f172a, 0.72));
            }

            // =====================================================================
            // 17. LIGHT IFV (8x8 WHEELED) — Pars IV 8x8, BTR-90, Stryker M1134
            // =====================================================================
            TankVisualStyle::LightIfvWheeled => {
                let axles = Self::wheeled_8x8_axle_xs(model);

                // Sculpted wheel-arch fender eyebrows over all 4 axles (leaves wheel wells visibly open!)
                {
                    let mut arch_pb = PathBuilder::fill();
                    for &ax in &axles {
                        self.push_rot_rect_to_builder(&mut arch_pb, tank.x, tank.y, hc, hs, ax - 6.8, -vhy + 1.0, 13.6, 2.6, hull_lift + 1.2);
                        self.push_rot_rect_to_builder(&mut arch_pb, tank.x, tank.y, hc, hs, ax - 6.8, vhy - 3.6, 13.6, 2.6, hull_lift + 1.2);
                    }
                    if let Ok(path) = arch_pb.build() {
                        window.paint_path(path, palette.hull_dark);
                    }
                }

                match model {
                    // -------------------------------------------------------------
                    // TR PARS IV 8x8: Sleek modern angular faceted Turkish 8x8 hull
                    // -------------------------------------------------------------
                    TankModelId::TrParsIv8x8 => {
                        let hull_poly: [(f32, f32); 10] = [
                            (vhx + 3.0, -8.5),
                            (vhx + 3.0, 8.5),
                            (vhx - 6.5, vhy - 2.6),
                            (-vhx + 6.5, vhy - 2.6),
                            (-vhx + 1.0, vhy - 5.2),
                            (-vhx + 0.5, vhy - 9.5),
                            (-vhx + 0.5, -vhy + 9.5),
                            (-vhx + 1.0, -vhy + 5.2),
                            (-vhx + 6.5, -vhy + 2.6),
                            (vhx - 6.5, -vhy + 2.6),
                        ];
                        self.fill_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, palette.hull_main);
                        paint_tsk_camo(window);
                        self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.4, hex_hsla(0x0f172a, 0.92));

                        // Faceted sloped side armor bevel strips (Pars IV signature)
                        self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 8.5, -vhy + 3.2, vhx * 1.55, 3.0, hull_lift, palette.hull_top.opacity(0.42));
                        self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 8.5, vhy - 6.2, vhx * 1.55, 3.0, hull_lift, palette.hull_top.opacity(0.42));

                        // Iconic Pars IV panoramic 3-pane armored driver glazing at front nose!
                        let glass_col = hex_hsla(0x0c1e2e, 0.96);
                        let glass_trim = hex_hsla(0x38bdf8, 0.62);
                        self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 5.5, -5.8, 4.6, 11.6, hull_lift, glass_col);
                        self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 5.5, -5.8, 4.6, 11.6, hull_lift, 1.0, glass_trim);
                        self.fill_rot_poly(
                            window, tank.x, tank.y, tank.hull_angle,
                            &[(vhx - 1.5, -6.5), (vhx - 5.2, -6.5), (vhx - 9.2, -11.8), (vhx - 4.8, -11.4)],
                            hull_lift, glass_col,
                        );
                        self.fill_rot_poly(
                            window, tank.x, tank.y, tank.hull_angle,
                            &[(vhx - 1.5, 6.5), (vhx - 5.2, 6.5), (vhx - 9.2, 11.8), (vhx - 4.8, 11.4)],
                            hull_lift, glass_col,
                        );

                        // Right-mid engine intake louvers + rear twin troop deck hatches
                        self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, 4.5, 7.2, 13.0, 6.2, hull_lift, hex_hsla(0x111827, 0.85));
                        self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.0, -10.5, 13.5, 9.2, hull_lift, palette.hull_top.opacity(0.36));
                        self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.0, 1.3, 13.5, 9.2, hull_lift, palette.hull_top.opacity(0.36));
                        self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.0, -10.5, 13.5, 9.2, hull_lift, 1.0, hex_hsla(0x0f172a, 0.72));
                        self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.0, 1.3, 13.5, 9.2, hull_lift, 1.0, hex_hsla(0x0f172a, 0.72));
                    }

                    // -------------------------------------------------------------
                    // RU BTR-90: Elongated boat-shaped pointed amphibious nose + louvers
                    // -------------------------------------------------------------
                    TankModelId::RuBtr90 => {
                        let hull_poly: [(f32, f32); 10] = [
                            (vhx + 4.8, -4.6),
                            (vhx + 4.8, 4.6),
                            (vhx - 7.5, vhy - 2.6),
                            (-vhx + 8.5, vhy - 2.6),
                            (-vhx + 1.0, vhy - 5.8),
                            (-vhx - 0.5, vhy - 10.2),
                            (-vhx - 0.5, -vhy + 10.2),
                            (-vhx + 1.0, -vhy + 5.8),
                            (-vhx + 8.5, -vhy + 2.6),
                            (vhx - 7.5, -vhy + 2.6),
                        ];
                        self.fill_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, palette.hull_main);
                        self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.4, hex_hsla(0x0f172a, 0.92));

                        // Pointed boat-prow glacis highlight + iconic wave-breaker trim vane!
                        self.fill_rot_poly(
                            window, tank.x, tank.y, tank.hull_angle,
                            &[(vhx + 3.8, -4.2), (vhx + 3.8, 4.2), (vhx - 8.5, vhy - 4.4), (vhx - 8.5, -vhy + 4.4)],
                            hull_lift, palette.hull_top.opacity(0.45),
                        );
                        self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 1.2, -9.0, 2.4, 18.0, hull_lift - 0.8, palette.hull_dark);
                        self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 1.2, -9.0, 2.4, 18.0, hull_lift - 0.8, 0.9, hex_hsla(0x0f172a, 0.85));

                        // Twin front vision shutters + side firing ports along upper hull chines
                        self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 13.5, -9.5, 5.2, 6.8, hull_lift, hex_hsla(0x0f172a, 0.88));
                        self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 13.5, 2.7, 5.2, 6.8, hull_lift, hex_hsla(0x0f172a, 0.88));
                        let mut ports_pb = PathBuilder::fill();
                        for &px_loc in &[-6.0, 1.5, 9.0] {
                            self.push_rot_rect_to_builder(&mut ports_pb, tank.x, tank.y, hc, hs, px_loc, -vhy + 3.4, 3.0, 2.0, hull_lift);
                            self.push_rot_rect_to_builder(&mut ports_pb, tank.x, tank.y, hc, hs, px_loc, vhy - 5.4, 3.0, 2.0, hull_lift);
                        }
                        if let Ok(path) = ports_pb.build() {
                            window.paint_path(path, hex_hsla(0x0f172a, 0.85));
                        }

                        // Rear twin engine exhaust louvers + twin amphibious water-jet shrouds at stern!
                        self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.5, -12.5, 13.5, 10.2, hull_lift, hex_hsla(0x111827, 0.86));
                        self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.5, 2.3, 13.5, 10.2, hull_lift, hex_hsla(0x111827, 0.86));
                        self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 2.6, -8.5, 3.4, 5.5, hull_lift + 1.0, hex_hsla(0x1e293b, 0.96));
                        self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 2.6, 3.0, 3.4, 5.5, hull_lift + 1.0, hex_hsla(0x1e293b, 0.96));
                    }

                    // -------------------------------------------------------------
                    // US STRYKER M1134 / DRAGOON: Flat-sloped American nose + slat rails
                    // -------------------------------------------------------------
                    _ => {
                        let hull_poly: [(f32, f32); 8] = [
                            (vhx + 2.0, -vhy + 5.6),
                            (vhx + 2.0, vhy - 5.6),
                            (vhx - 5.0, vhy - 2.8),
                            (-vhx + 1.5, vhy - 2.8),
                            (-vhx + 0.5, vhy - 4.8),
                            (-vhx + 0.5, -vhy + 4.8),
                            (-vhx + 1.5, -vhy + 2.8),
                            (vhx - 5.0, -vhy + 2.8),
                        ];
                        self.fill_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, palette.hull_main);
                        self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.4, hex_hsla(0x0f172a, 0.92));

                        // Flat wide sloped Stryker front glacis plate
                        self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 10.5, -vhy + 5.8, 11.5, vhy * 2.0 - 11.6, hull_lift, palette.hull_top.opacity(0.45));

                        // Left-offset driver hatch & periscope ring + right-front engine louver grille!
                        let drv = self.w2s_rot(tank.x, tank.y, tank.hull_angle, vhx - 14.5, -8.2, hull_lift);
                        fill_screen_circle_quad(window, drv.x.into(), drv.y.into(), 4.2 * self.zoom, palette.hull_dark);
                        stroke_screen_circle_quad(window, drv.x.into(), drv.y.into(), 4.2 * self.zoom, (1.1 * self.zoom).max(0.8), hex_hsla(0x0f172a, 0.85));
                        self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 18.5, 2.4, 12.0, 11.2, hull_lift, hex_hsla(0x111827, 0.88));
                        let mut louv = PathBuilder::stroke(px((1.0 * self.zoom).max(0.7)));
                        for i in 0..4 {
                            let lx = vhx - 16.8 + i as f32 * 2.8;
                            louv.move_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, lx, 3.0, hull_lift));
                            louv.line_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, lx, 13.0, hull_lift));
                        }
                        if let Ok(path) = louv.build() {
                            window.paint_path(path, hex_hsla(0x94a3b8, 0.34));
                        }

                        // Iconic Stryker side applique / slat rail bars along upper flanks
                        let mut rail_pb = PathBuilder::stroke(px((1.5 * self.zoom).max(1.0)));
                        rail_pb.move_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, -vhx + 3.0, -vhy + 1.8, hull_lift));
                        rail_pb.line_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, vhx - 6.0, -vhy + 1.8, hull_lift));
                        rail_pb.move_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, -vhx + 3.0, vhy - 1.8, hull_lift));
                        rail_pb.line_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, vhx - 6.0, vhy - 1.8, hull_lift));
                        if let Ok(path) = rail_pb.build() {
                            window.paint_path(path, hex_hsla(0x64748b, 0.78));
                        }

                        // Rear roof squad hatches + rear stowage rack
                        self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 6.5, -11.0, 13.5, 22.0, hull_lift, palette.hull_top.opacity(0.32));
                        self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 6.5, -11.0, 13.5, 22.0, hull_lift, 1.0, hex_hsla(0x0f172a, 0.72));
                        self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 2.2, -11.5, 3.6, 23.0, hull_lift + 0.4, hex_hsla(0x1e293b, 0.92));
                    }
                }
            }
        }
    }

    /// Draws authentic real-world top-down 2.5D turret geometry, ERA cheek wedges, bustle baskets,
    /// blow-off panels, optics, smoke launchers, and RCWS weapon stations for all 15 MBT families.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_tank_turret_25d(
        &self,
        window: &mut Window,
        tank: &TankSnapshot,
        style: TankVisualStyle,
        palette: &TankPalette,
        _realistic_paint: bool,
        tc: f32,
        ts: f32,
        turret_lift: f32,
    ) {
        let model = tank.tank_model;

        // Shared helper for painting a compact RCWS (SARP / CROWS / FLW-200 / PKTM)
        let draw_rcws = |window: &mut Window, rx: f32, ry: f32| {
            self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, rx - 3.2, ry - 3.0, 6.4, 6.0, turret_lift - 1.5, hex_hsla(0x1e293b, 0.96));
            self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, rx - 3.2, ry - 3.0, 6.4, 6.0, turret_lift - 1.5, 1.0, hex_hsla(0x64748b, 0.85));
            // RCWS mini gun barrel
            self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, rx + 2.5, ry - 0.9, 9.5, 1.8, turret_lift - 1.5, hex_hsla(0x0f172a, 1.0));
        };

        match style {
            // =====================================================================
            // 1. M48A5 PATTON / M48A5T2 — Round dome Patton turret + M19 cupola
            // =====================================================================
            TankVisualStyle::M48Patton => {
                // Rear bustle basket
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -24.0, -9.5, 5.5, 19.0, turret_lift, hex_hsla(0x1a2029, 0.90));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -24.0, -9.5, 5.5, 19.0, turret_lift, 1.2, hex_hsla(0x475569, 0.85));
                let t_poly: [(f32, f32); 10] = [
                    (17.5, -7.2), (17.5, 7.2), (11.0, 14.5), (1.0, 16.5), (-10.0, 14.5),
                    (-18.5, 8.8), (-18.5, -8.8), (-10.0, -14.5), (1.0, -16.5), (11.0, -14.5),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, hex_hsla(0x0f172a, 0.90));
                // M19 Commander cupola (right) + loader hatch (left)
                let cup = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -2.5, 5.8, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, -6.0, turret_lift);
                fill_screen_circle_quad(window, cup.x.into(), cup.y.into(), 6.8 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cup.x.into(), cup.y.into(), 6.8 * self.zoom, (1.4 * self.zoom).max(1.0), palette.accent);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.6 * self.zoom, palette.hull_dark);
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 2.0, 4.8, 10.0, 1.8, turret_lift, hex_hsla(0x0f172a, 1.0));
            }

            // =====================================================================
            // 2. M60A1 AOS / M60A3 TTS — Elongated needle-nose cast turret + xenon light
            // =====================================================================
            TankVisualStyle::M60Patton => {
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -26.0, -10.0, 6.5, 20.0, turret_lift, hex_hsla(0x1a2029, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -26.0, -10.0, 6.5, 20.0, turret_lift, 1.3, hex_hsla(0x475569, 0.85));
                let t_poly: [(f32, f32); 12] = [
                    (21.0, -5.8), (21.0, 5.8), (15.5, 13.5), (6.5, 16.8), (-3.5, 16.0), (-14.5, 12.2),
                    (-20.0, 8.8), (-20.0, -8.8), (-14.5, -12.2), (-3.5, -16.0), (6.5, -16.8), (15.5, -13.5),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, hex_hsla(0x0f172a, 0.90));
                // AN/VSS-3 xenon searchlight over mantlet
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 13.5, -4.5, 6.0, 5.2, turret_lift, hex_hsla(0x1e293b, 0.96));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 18.8, -3.5, 1.4, 3.2, turret_lift, hex_hsla(0xfef08a, 0.85));
                // M19 cupola + loader hatch
                let cup = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 5.6, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.5, -6.2, turret_lift);
                fill_screen_circle_quad(window, cup.x.into(), cup.y.into(), 7.0 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cup.x.into(), cup.y.into(), 7.0 * self.zoom, (1.4 * self.zoom).max(1.0), palette.accent);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.6 * self.zoom, palette.hull_dark);
            }

            // =====================================================================
            // 3. TR M60TM (Sabra Mk.II) — Angular modular wedge composite turret + SARP
            // =====================================================================
            TankVisualStyle::M60TmSabra => {
                // Wide rear bustle stowage rack
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -27.5, -13.0, 7.5, 26.0, turret_lift, hex_hsla(0x1a2029, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -27.5, -13.0, 7.5, 26.0, turret_lift, 1.3, hex_hsla(0x475569, 0.85));
                // Iconic angular Sabra/M60TM composite wedge armor turret!
                let t_poly: [(f32, f32); 8] = [
                    (23.5, -6.2), (23.5, 6.2), (12.0, 17.8), (-14.0, 17.2),
                    (-20.5, 13.0), (-20.5, -13.0), (-14.0, -17.2), (12.0, -17.8),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, hex_hsla(0x0f172a, 0.92));
                // Modular composite armor cheek bevel highlights
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(22.0, -6.0), (11.5, -16.8), (3.5, -14.5), (15.5, -5.0)], turret_lift, palette.hull_top.opacity(0.55));
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(22.0, 6.0), (11.5, 16.8), (3.5, 14.5), (15.5, 5.0)], turret_lift, palette.hull_top.opacity(0.55));
                // Aselsan SARP RCWS on roof + commander hatch + thermal sight
                draw_rcws(window, -4.0, 6.8);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.5, -6.5, turret_lift);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.8 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.8 * self.zoom, (1.2 * self.zoom).max(0.9), palette.accent);
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.0, 5.2, 5.8, 4.6, turret_lift, hex_hsla(0x0f172a, 0.92));
            }

            // =====================================================================
            // 4. US ABRAMS (M1A1 SA / M1A1 / M1A2 SEPv3) — Wide wedge + blow-off panels!
            // =====================================================================
            TankVisualStyle::Abrams => {
                let is_sepv3 = model == TankModelId::UsM1A2Sepv3;
                let has_crows = matches!(model, TankModelId::UsM1A1Sa | TankModelId::UsM1A2Sepv3);
                // Rear turret bustle rack
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -30.5, -14.5, 6.5, 29.0, turret_lift, hex_hsla(0x1a2029, 0.90));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -30.5, -14.5, 6.5, 29.0, turret_lift, 1.3, hex_hsla(0x475569, 0.85));
                // Massive iconic wide Abrams slab-wedge turret
                let t_poly: [(f32, f32); 8] = [
                    (22.5, -7.8), (22.5, 7.8), (11.5, 19.2), (-23.5, 17.8),
                    (-24.5, 15.0), (-24.5, -15.0), (-23.5, -17.8), (11.5, -19.2),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, hex_hsla(0x0f172a, 0.92));
                // Signature Abrams twin rear blow-off ammo compartment panels!
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -22.5, -14.0, 12.0, 12.2, turret_lift, palette.hull_top.opacity(0.42));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -22.5, -14.0, 12.0, 12.2, turret_lift, 1.1, hex_hsla(0x0f172a, 0.72));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -22.5, 1.8, 12.0, 12.2, turret_lift, palette.hull_top.opacity(0.42));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -22.5, 1.8, 12.0, 12.2, turret_lift, 1.1, hex_hsla(0x0f172a, 0.72));
                // Right-front GPS gunner's primary sight doghouse
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 8.5, 6.2, 6.8, 5.4, turret_lift, hex_hsla(0x111827, 0.92));
                // CITV independent thermal viewer on M1A2 SEPv3 (left-front roof)
                if is_sepv3 {
                    let citv = self.w2s_rot(tank.x, tank.y, tank.turret_angle, 7.5, -8.2, turret_lift);
                    fill_screen_circle_quad(window, citv.x.into(), citv.y.into(), 3.6 * self.zoom, hex_hsla(0x0f172a, 0.95));
                    stroke_screen_circle_quad(window, citv.x.into(), citv.y.into(), 3.6 * self.zoom, (1.0 * self.zoom).max(0.8), hex_hsla(0x38bdf8, 0.8));
                }
                // Commander hatch + CROWS RWS (on SA / SEPv3) + Loader hatch
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 7.0, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.5, -7.2, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.2 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.2 * self.zoom, (1.4 * self.zoom).max(1.0), palette.accent);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.6 * self.zoom, palette.hull_dark);
                if has_crows {
                    draw_rcws(window, 1.5, 6.8);
                }
            }

            // =====================================================================
            // 5. SOVIET EARLY (T-55AM / T-62M) — Egg dome + BDD eyebrow cheek blocks!
            // =====================================================================
            TankVisualStyle::SovietEarly => {
                // Smooth cast egg/hemispherical dome turret
                let t_poly: [(f32, f32); 12] = [
                    (17.5, -6.0), (17.5, 6.0), (13.0, 14.0), (4.5, 17.0), (-5.5, 16.2), (-14.0, 12.0),
                    (-17.8, 5.5), (-17.8, -5.5), (-14.0, -12.0), (-5.5, -16.2), (4.5, -17.0), (13.0, -14.0),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, hex_hsla(0x0f172a, 0.92));
                // Signature BDD "Brezhnev Eyebrows" composite cheek armor blocks!
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(20.0, -5.8), (15.5, -15.2), (7.5, -16.8), (13.0, -6.5)], turret_lift, palette.hull_top.opacity(0.75));
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(20.0, 5.8), (15.5, 15.2), (7.5, 16.8), (13.0, 6.5)], turret_lift, palette.hull_top.opacity(0.75));
                // Luna IR searchlight + twin hatches + DShK AA MG
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 13.0, 6.2, 4.4, 4.4, turret_lift, hex_hsla(0x1e293b, 0.96));
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, -5.8, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 5.8, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, (1.3 * self.zoom).max(0.9), palette.accent);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.8 * self.zoom, palette.hull_dark);
            }

            // =====================================================================
            // 6. T-72A/B & T-72B3M — Circular dome + Kontakt-5 wedge ERA on B3M
            // =====================================================================
            TankVisualStyle::T72Series => {
                let is_b3m = model == TankModelId::RuT72B3M;
                // Rear stowage box + snorkel
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -21.5, -10.0, 5.5, 20.0, turret_lift, palette.hull_dark);
                let t_poly: [(f32, f32); 12] = [
                    (17.5, -6.0), (17.5, 6.0), (13.5, 13.8), (5.5, 17.0), (-4.0, 16.5), (-12.5, 13.0),
                    (-16.8, 6.5), (-16.8, -6.5), (-12.5, -13.0), (-4.0, -16.5), (5.5, -17.0), (13.5, -13.8),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, hex_hsla(0x0f172a, 0.92));
                if is_b3m {
                    // Iconic angled Kontakt-5 arrowhead ERA cheek wedges on T-72B3M!
                    self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(21.0, -5.5), (12.5, -17.2), (6.0, -15.0), (14.5, -5.0)], turret_lift, palette.hull_top.opacity(0.82));
                    self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(21.0, 5.5), (12.5, 17.2), (6.0, 15.0), (14.5, 5.0)], turret_lift, palette.hull_top.opacity(0.82));
                    self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(21.0, -5.5), (12.5, -17.2), (6.0, -15.0), (14.5, -5.0)], turret_lift, 1.2, hex_hsla(0x0f172a, 0.85));
                    self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(21.0, 5.5), (12.5, 17.2), (6.0, 15.0), (14.5, 5.0)], turret_lift, 1.2, hex_hsla(0x0f172a, 0.85));
                    // Sosna-U thermal sight
                    self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.5, -8.0, 5.0, 4.2, turret_lift, hex_hsla(0x0f172a, 0.95));
                } else {
                    // Kontakt-1 bricks + Luna IR light on T-72A/B
                    let mut k1 = PathBuilder::fill();
                    self.push_rot_rect_to_builder(&mut k1, tank.x, tank.y, tc, ts, 12.0, -14.2, 5.0, 4.0, turret_lift);
                    self.push_rot_rect_to_builder(&mut k1, tank.x, tank.y, tc, ts, 12.0, 10.2, 5.0, 4.0, turret_lift);
                    if let Ok(path) = k1.build() {
                        window.paint_path(path, palette.hull_dark);
                    }
                    self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 14.0, 6.2, 4.2, 4.2, turret_lift, hex_hsla(0x1e293b, 0.96));
                }
                // Twin hatches + NSVT 12.7mm
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 5.8, turret_lift);
                let gnr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, -5.8, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, (1.4 * self.zoom).max(0.9), palette.accent);
                fill_screen_circle_quad(window, gnr.x.into(), gnr.y.into(), 4.8 * self.zoom, palette.hull_dark);
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -1.0, 9.2, 13.0, 1.8, turret_lift, hex_hsla(0x0f172a, 1.0));
            }

            // =====================================================================
            // 7. RU T-80U — Wide sculpted turret with thick Kontakt-5 chevron cheeks
            // =====================================================================
            TankVisualStyle::T80U => {
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -22.0, -11.5, 5.5, 23.0, turret_lift, palette.hull_dark);
                let t_poly: [(f32, f32); 10] = [
                    (20.5, -5.8), (20.5, 5.8), (11.5, 17.8), (-4.0, 17.2), (-14.5, 13.0),
                    (-17.8, 7.0), (-17.8, -7.0), (-14.5, -13.0), (-4.0, -17.2), (11.5, -17.8),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, hex_hsla(0x0f172a, 0.92));
                // Heavy Kontakt-5 chevron cheeks
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(21.5, -5.5), (12.0, -18.2), (5.0, -15.5), (14.0, -5.0)], turret_lift, palette.hull_top.opacity(0.75));
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(21.5, 5.5), (12.0, 18.2), (5.0, 15.5), (14.0, 5.0)], turret_lift, palette.hull_top.opacity(0.75));
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 5.8, turret_lift);
                let gnr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, -5.8, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, (1.4 * self.zoom).max(0.9), palette.accent);
                fill_screen_circle_quad(window, gnr.x.into(), gnr.y.into(), 4.8 * self.zoom, palette.hull_dark);
            }

            // =====================================================================
            // 8. RU T-90M PRORYV — Welded angular turret + Relikt wedges + rear bustle + RCWS
            // =====================================================================
            TankVisualStyle::T90MProryv => {
                // Iconic T-90M rear external ammo bustle box + side slat bars!
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -26.5, -12.0, 9.5, 24.0, turret_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -26.5, -12.0, 9.5, 24.0, turret_lift, 1.3, hex_hsla(0x0f172a, 0.90));
                // Angular welded Proryv turret with deep Relikt cheek wedges
                let t_poly: [(f32, f32); 8] = [
                    (22.5, -6.2), (22.5, 6.2), (11.0, 18.6), (-12.5, 17.5),
                    (-18.0, 12.5), (-18.0, -12.5), (-12.5, -17.5), (11.0, -18.6),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, hex_hsla(0x0f172a, 0.92));
                // Relikt angled cheek panels
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(22.0, -6.0), (11.5, -17.8), (4.0, -15.2), (14.5, -5.2)], turret_lift, palette.hull_top.opacity(0.65));
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(22.0, 6.0), (11.5, 17.8), (4.0, 15.2), (14.5, 5.2)], turret_lift, palette.hull_top.opacity(0.65));
                // Commander panoramic sight + UDP T05BV-1 RCWS on roof
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 6.0, turret_lift);
                let gnr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, -6.0, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, (1.4 * self.zoom).max(0.9), palette.accent);
                fill_screen_circle_quad(window, gnr.x.into(), gnr.y.into(), 4.6 * self.zoom, palette.hull_dark);
                draw_rcws(window, -11.5, 7.2);
            }

            // =====================================================================
            // 9. LEOPARD 1 (1A1 cast / 1A3 welded angular / 1A5 bolted Lexan)
            // =====================================================================
            TankVisualStyle::Leopard1 => {
                let is_welded_1a3 = matches!(model, TankModelId::TrLeopard1A3 | TankModelId::DeLeopard1A3);
                let is_1a5 = model == TankModelId::DeLeopard1A5;
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -28.0, -12.0, 8.5, 24.0, turret_lift, hex_hsla(0x1a2029, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -28.0, -12.0, 8.5, 24.0, turret_lift, 1.3, hex_hsla(0x475569, 0.85));
                if is_welded_1a3 {
                    // Iconic angular welded spaced-armor Leopard 1A3 turret!
                    let t_poly: [(f32, f32); 8] = [
                        (21.0, -6.5), (21.0, 6.5), (10.0, 16.5), (-14.5, 16.0),
                        (-20.0, 12.2), (-20.0, -12.2), (-14.5, -16.0), (10.0, -16.5),
                    ];
                    self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                    self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, hex_hsla(0x0f172a, 0.92));
                } else {
                    let t_poly: [(f32, f32); 8] = [
                        (19.5, -6.8), (19.5, 6.8), (11.5, 15.2), (-9.5, 15.8),
                        (-19.5, 12.2), (-19.5, -12.2), (-9.5, -15.8), (11.5, -15.2),
                    ];
                    self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                    self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, hex_hsla(0x0f172a, 0.92));
                }
                if is_1a5 {
                    // EMES-18 thermal sight doghouse
                    self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.0, 5.2, 6.2, 5.2, turret_lift, hex_hsla(0x111827, 0.94));
                }
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 5.8, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, -5.8, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, (1.4 * self.zoom).max(0.9), palette.accent);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.6 * self.zoom, palette.hull_dark);
            }

            // =====================================================================
            // 10. LEOPARD 2A4 — Iconic boxy vertical-front slab turret + recessed EMES-15!
            // =====================================================================
            TankVisualStyle::Leopard2A4 => {
                // Rear bustle stowage rack
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -29.5, -14.0, 6.5, 28.0, turret_lift, hex_hsla(0x1a2029, 0.90));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -29.5, -14.0, 6.5, 28.0, turret_lift, 1.3, hex_hsla(0x475569, 0.85));
                // Classic Leopard 2A4 boxy flat-front rectangular slab turret!
                let t_poly: [(f32, f32); 8] = [
                    (20.5, -17.5), (20.5, 17.5), (14.5, 18.2), (-22.5, 17.0),
                    (-23.5, 14.5), (-23.5, -14.5), (-22.5, -17.0), (14.5, -18.2),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, hex_hsla(0x0f172a, 0.92));
                // Recessed EMES-15 sight cutout (right-front) — unmistakable 2A4 signature!
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 13.5, 6.5, 7.2, 6.2, turret_lift, hex_hsla(0x0f172a, 0.95));
                // Rear bustle ammo door panel + twin hatches + smoke launchers
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -21.0, -13.0, 11.0, 26.0, turret_lift, palette.hull_top.opacity(0.32));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -21.0, -13.0, 11.0, 26.0, turret_lift, 1.0, hex_hsla(0x0f172a, 0.65));
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -2.5, 6.5, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -2.5, -6.5, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, (1.4 * self.zoom).max(0.9), palette.accent);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.6 * self.zoom, palette.hull_dark);
            }

            // =====================================================================
            // 11. LEOPARD 2A5 / 2A7+ — Iconic SHARP ARROWHEAD WEDGE (Spitzkeil) TURRET!
            // =====================================================================
            TankVisualStyle::Leopard2Arrow => {
                let is_2a7 = model == TankModelId::DeLeopard2A7Plus;
                // Rear bustle rack
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -30.5, -14.0, 6.8, 28.0, turret_lift, hex_hsla(0x1a2029, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -30.5, -14.0, 6.8, 28.0, turret_lift, 1.3, hex_hsla(0x475569, 0.85));
                // Main turret body + iconic sharp forward Spitzkeil arrowhead wedges!
                let t_poly: [(f32, f32); 8] = [
                    (27.5, -5.2), (27.5, 5.2), (11.5, 19.2), (-23.0, 17.2),
                    (-24.0, 14.5), (-24.0, -14.5), (-23.0, -17.2), (11.5, -19.2),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                // Arrowhead wedge armor bevel highlights
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(27.0, -5.0), (11.5, -18.5), (5.0, -15.5), (18.5, -5.0)], turret_lift, palette.hull_top.opacity(0.62));
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(27.0, 5.0), (11.5, 18.5), (5.0, 15.5), (18.5, 5.0)], turret_lift, palette.hull_top.opacity(0.62));
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, hex_hsla(0x0f172a, 0.92));
                // Elevated roof-mounted EMES-15 + PERI-R17A2 panoramic sight
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.0, 6.0, 6.2, 5.2, turret_lift, hex_hsla(0x0f172a, 0.94));
                let peri = self.w2s_rot(tank.x, tank.y, tank.turret_angle, 2.5, 9.5, turret_lift);
                fill_screen_circle_quad(window, peri.x.into(), peri.y.into(), 3.2 * self.zoom, hex_hsla(0x111827, 0.96));
                stroke_screen_circle_quad(window, peri.x.into(), peri.y.into(), 3.2 * self.zoom, (1.0 * self.zoom).max(0.8), hex_hsla(0x38bdf8, 0.8));
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.5, 6.5, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.5, -6.5, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, (1.4 * self.zoom).max(0.9), palette.accent);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.6 * self.zoom, palette.hull_dark);
                if is_2a7 {
                    draw_rcws(window, -13.0, -7.5);
                }
            }

            // =====================================================================
            // 12. TR ALTAY — Sculpted elongated composite turret + SARP + AKKOR APS!
            // =====================================================================
            TankVisualStyle::Altay => {
                // Rear armored bustle rack
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -31.5, -13.5, 6.5, 27.0, turret_lift, hex_hsla(0x1a2029, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -31.5, -13.5, 6.5, 27.0, turret_lift, 1.3, hex_hsla(0x475569, 0.85));
                // Long modern sculpted Altay composite wedge-bustle turret
                let t_poly: [(f32, f32); 8] = [
                    (25.0, -6.8), (25.0, 6.8), (12.5, 18.8), (-24.0, 17.5),
                    (-25.5, 14.5), (-25.5, -14.5), (-24.0, -17.5), (12.5, -18.8),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                // Sculpted cheek bevel highlights
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(24.0, -6.5), (12.5, -18.0), (4.5, -15.5), (16.5, -5.8)], turret_lift, palette.hull_top.opacity(0.58));
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(24.0, 6.5), (12.5, 18.0), (4.5, 15.5), (16.5, 5.8)], turret_lift, palette.hull_top.opacity(0.58));
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, hex_hsla(0x0f172a, 0.92));
                // Rear blow-off ammo roof panels
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -23.0, -13.0, 11.5, 26.0, turret_lift, palette.hull_top.opacity(0.35));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -23.0, -13.0, 11.5, 26.0, turret_lift, 1.0, hex_hsla(0x0f172a, 0.70));
                // AKKOR Active Protection System (APS) twin corner launcher pods!
                let mut akkor = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut akkor, tank.x, tank.y, tc, ts, 4.0, -19.2, 5.5, 2.8, turret_lift);
                self.push_rot_rect_to_builder(&mut akkor, tank.x, tank.y, tc, ts, 4.0, 16.4, 5.5, 2.8, turret_lift);
                if let Ok(path) = akkor.build() {
                    window.paint_path(path, hex_hsla(0x334155, 0.96));
                }
                // Aselsan SARP RCWS + Commander panoramic sight + twin hatches
                draw_rcws(window, -11.5, -7.2);
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -2.5, 6.8, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -2.5, -6.8, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, (1.4 * self.zoom).max(0.9), palette.accent);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.6 * self.zoom, palette.hull_dark);
                let sight = self.w2s_rot(tank.x, tank.y, tank.turret_angle, 7.5, 7.5, turret_lift);
                fill_screen_circle_quad(window, sight.x.into(), sight.y.into(), 3.2 * self.zoom, hex_hsla(0x0f172a, 0.95));
                stroke_screen_circle_quad(window, sight.x.into(), sight.y.into(), 3.2 * self.zoom, (1.0 * self.zoom).max(0.8), hex_hsla(0x38bdf8, 0.8));
            }

            // =====================================================================
            // 13. UK CENTURION Mk.10 / VICKERS Mk.3 — Classic boxy British turret + bins
            // =====================================================================
            TankVisualStyle::CenturionVickers => {
                // Classic square rear bustle stowage bin + side bins
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -25.0, -10.5, 6.8, 21.0, turret_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -25.0, -10.5, 6.8, 21.0, turret_lift, 1.2, hex_hsla(0x0f172a, 0.85));
                let t_poly: [(f32, f32); 8] = [
                    (19.0, -8.5), (19.0, 8.5), (10.5, 16.0), (-14.0, 15.2),
                    (-18.8, 11.5), (-18.8, -11.5), (-14.0, -15.2), (10.5, -16.0),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, hex_hsla(0x0f172a, 0.92));
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 5.5, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.0, -5.5, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.4 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.4 * self.zoom, (1.4 * self.zoom).max(0.9), palette.accent);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.5 * self.zoom, palette.hull_dark);
            }

            // =====================================================================
            // 14. UK CHIEFTAIN Mk.10 — Stillbrew arrowhead cheeks + left IR searchlight
            // =====================================================================
            TankVisualStyle::Chieftain => {
                let t_poly: [(f32, f32); 8] = [
                    (23.5, -5.8), (23.5, 5.8), (11.0, 16.2), (-9.0, 16.5),
                    (-21.5, 12.0), (-21.5, -12.0), (-9.0, -16.5), (11.0, -16.2),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                // Stillbrew composite cheek armor blocks
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(22.5, -5.8), (10.5, -15.6), (3.5, -13.8), (14.5, -5.4)], turret_lift, palette.hull_top.opacity(0.65));
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(22.5, 5.8), (10.5, 15.6), (3.5, 13.8), (14.5, 5.4)], turret_lift, palette.hull_top.opacity(0.65));
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, hex_hsla(0x0f172a, 0.92));
                // Left armored IR searchlight + right stowage bin
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -1.5, -19.8, 10.5, 4.4, turret_lift, palette.hull_dark);
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -12.0, 15.4, 15.0, 4.0, turret_lift, palette.hull_dark);
                let cup = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 5.0, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.5, -5.5, turret_lift);
                fill_screen_circle_quad(window, cup.x.into(), cup.y.into(), 6.2 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cup.x.into(), cup.y.into(), 6.2 * self.zoom, (1.4 * self.zoom).max(0.9), palette.accent);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.5 * self.zoom, palette.hull_dark);
            }

            // =====================================================================
            // 15. UK CHALLENGER (1 / 2 / 3) — Massive Dorchester/Chobham angular turret!
            // =====================================================================
            TankVisualStyle::Challenger => {
                let is_ch3 = model == TankModelId::UkChallenger3;
                // Rear stowage basket
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -29.5, -13.5, 6.5, 27.0, turret_lift, hex_hsla(0x1a2029, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -29.5, -13.5, 6.5, 27.0, turret_lift, 1.3, hex_hsla(0x475569, 0.85));
                // Massive wide British Chobham/Dorchester wedge turret
                let t_poly: [(f32, f32); 8] = [
                    (23.5, -7.5), (23.5, 7.5), (12.0, 19.6), (-19.5, 18.4),
                    (-23.5, 14.5), (-23.5, -14.5), (-19.5, -18.4), (12.0, -19.6),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(22.5, -7.2), (12.0, -18.8), (2.5, -16.2), (14.5, -6.5)], turret_lift, palette.hull_top.opacity(0.55));
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &[(22.5, 7.2), (12.0, 18.8), (2.5, 16.2), (14.5, 6.5)], turret_lift, palette.hull_top.opacity(0.55));
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, hex_hsla(0x0f172a, 0.92));
                // TOGS armored thermal sight over mantlet + Trophy APS pods on Challenger 3
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 14.5, -3.5, 6.2, 7.0, turret_lift, palette.hull_dark);
                if is_ch3 {
                    let mut aps = PathBuilder::fill();
                    self.push_rot_rect_to_builder(&mut aps, tank.x, tank.y, tc, ts, 2.5, -20.2, 5.8, 2.8, turret_lift);
                    self.push_rot_rect_to_builder(&mut aps, tank.x, tank.y, tc, ts, 2.5, 17.4, 5.8, 2.8, turret_lift);
                    if let Ok(path) = aps.build() {
                        window.paint_path(path, hex_hsla(0x334155, 0.96));
                    }
                }
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 6.8, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.5, -6.8, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.4 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.4 * self.zoom, (1.4 * self.zoom).max(0.9), palette.accent);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.6 * self.zoom, palette.hull_dark);
            }

            // =====================================================================
            // 16. LIGHT IFV (TRACKED) TURRET + SIDE-MOUNTED ATGM / TOW LAUNCHER POD!
            // =====================================================================
            TankVisualStyle::LightIfvTracked => {
                // Compact angular IFV autocannon turret
                let t_poly: [(f32, f32); 8] = [
                    (15.5, -5.8), (15.5, 5.8), (7.5, 13.0), (-12.5, 12.2),
                    (-15.5, 8.8), (-15.5, -8.8), (-12.5, -12.2), (7.5, -13.0),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.4, hex_hsla(0x0f172a, 0.92));

                // Side-mounted armored ATGM / TOW twin-tube launcher pod (right flank of turret!)
                let ready = tank.atgm_cooldown <= 0.05;
                self.fill_rot_rect(
                    window, tank.x, tank.y, tank.turret_angle,
                    -6.0, 11.8, 17.5, 7.6,
                    turret_lift - 1.2,
                    hex_hsla(0x1e293b, 0.98),
                );
                self.stroke_rot_rect(
                    window, tank.x, tank.y, tank.turret_angle,
                    -6.0, 11.8, 17.5, 7.6,
                    turret_lift - 1.2,
                    1.2,
                    if ready { hex_hsla(0xf59e0b, 0.95) } else { hex_hsla(0x475569, 0.85) },
                );
                // Twin missile tube nose caps (amber glow when ATGM is loaded & ready!)
                self.fill_rot_rect(
                    window, tank.x, tank.y, tank.turret_angle,
                    9.8, 12.8, 2.4, 2.2,
                    turret_lift - 1.2,
                    if ready { hex_hsla(0xfbbf24, 1.0) } else { hex_hsla(0x334155, 0.9) },
                );
                self.fill_rot_rect(
                    window, tank.x, tank.y, tank.turret_angle,
                    9.8, 16.0, 2.4, 2.2,
                    turret_lift - 1.2,
                    if ready { hex_hsla(0xfbbf24, 1.0) } else { hex_hsla(0x334155, 0.9) },
                );

                // Commander optic + hatch
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, -4.0, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 4.2 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 4.2 * self.zoom, (1.2 * self.zoom).max(0.8), palette.accent);
                let opt = self.w2s_rot(tank.x, tank.y, tank.turret_angle, 5.5, -5.5, turret_lift);
                fill_screen_circle_quad(window, opt.x.into(), opt.y.into(), 2.8 * self.zoom, hex_hsla(0x0f172a, 0.96));
                stroke_screen_circle_quad(window, opt.x.into(), opt.y.into(), 2.8 * self.zoom, (0.9 * self.zoom).max(0.7), hex_hsla(0x38bdf8, 0.85));
            }

            // =====================================================================
            // 17. LIGHT IFV (8x8 WHEELED) — Distinct Turrets for Pars IV, BTR-90, Stryker!
            // =====================================================================
            TankVisualStyle::LightIfvWheeled => {
                let ready = tank.atgm_cooldown <= 0.05;
                let pod_trim = if ready {
                    hex_hsla(0xf59e0b, 0.96)
                } else {
                    hex_hsla(0x475569, 0.85)
                };
                let tip_col = if ready {
                    hex_hsla(0xfbbf24, 1.0)
                } else {
                    hex_hsla(0x334155, 0.9)
                };

                match model {
                    // TR PARS IV 8x8: Faceted FNSS Teber remote turret + side OMTAS ATGM pod
                    TankModelId::TrParsIv8x8 => {
                        let t_poly: [(f32, f32); 8] = [
                            (16.5, -5.2), (16.5, 5.2), (7.0, 12.8), (-11.5, 11.8),
                            (-16.0, 7.2), (-16.0, -7.2), (-11.5, -11.8), (7.0, -12.8),
                        ];
                        self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                        self.fill_rot_poly(
                            window, tank.x, tank.y, tank.turret_angle,
                            &[(15.5, -4.8), (6.8, -11.8), (-1.0, -10.5), (9.5, -4.4)],
                            turret_lift, palette.hull_top.opacity(0.55),
                        );
                        self.fill_rot_poly(
                            window, tank.x, tank.y, tank.turret_angle,
                            &[(15.5, 4.8), (6.8, 11.8), (-1.0, 10.5), (9.5, 4.4)],
                            turret_lift, palette.hull_top.opacity(0.55),
                        );
                        self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.4, hex_hsla(0x0f172a, 0.92));

                        // Armored right-flank twin OMTAS/UMTAS ATGM pod
                        self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -5.5, 11.4, 17.5, 7.4, turret_lift - 1.2, hex_hsla(0x1e293b, 0.98));
                        self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -5.5, 11.4, 17.5, 7.4, turret_lift - 1.2, 1.2, pod_trim);
                        self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 10.2, 12.4, 2.4, 2.1, turret_lift - 1.2, tip_col);
                        self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 10.2, 15.6, 2.4, 2.1, turret_lift - 1.2, tip_col);

                        // Modern independent thermal mast + remote sensor dome
                        let mast = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.0, -4.2, turret_lift);
                        fill_screen_circle_quad(window, mast.x.into(), mast.y.into(), 3.6 * self.zoom, hex_hsla(0x0f172a, 0.96));
                        stroke_screen_circle_quad(window, mast.x.into(), mast.y.into(), 3.6 * self.zoom, (1.1 * self.zoom).max(0.8), hex_hsla(0x38bdf8, 0.85));
                    }

                    // RU BTR-90: Compact Russian Berezhok turret + TWIN Kornet ATGM launchers (both sides!)
                    TankModelId::RuBtr90 => {
                        let t_poly: [(f32, f32); 10] = [
                            (14.5, -5.0), (14.5, 5.0), (9.0, 11.5), (0.0, 12.4), (-10.5, 10.5),
                            (-14.2, 5.5), (-14.2, -5.5), (-10.5, -10.5), (0.0, -12.4), (9.0, -11.5),
                        ];
                        self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                        self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.4, hex_hsla(0x0f172a, 0.92));

                        // Signature Berezhok TWIN Kornet ATGM pods (2 tubes on left + 2 tubes on right!)
                        for &py in &[-17.2, 11.2] {
                            self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -7.0, py, 16.5, 6.0, turret_lift - 1.2, hex_hsla(0x1e293b, 0.98));
                            self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -7.0, py, 16.5, 6.0, turret_lift - 1.2, 1.1, pod_trim);
                            self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.8, py + 0.8, 2.2, 1.8, turret_lift - 1.2, tip_col);
                            self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.8, py + 3.4, 2.2, 1.8, turret_lift - 1.2, tip_col);
                        }

                        // Twin compact hatches + panoramic sight
                        let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.5, 3.8, turret_lift);
                        let gnr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.5, -3.8, turret_lift);
                        fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 3.6 * self.zoom, palette.hull_dark);
                        stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 3.6 * self.zoom, (1.1 * self.zoom).max(0.8), palette.accent);
                        fill_screen_circle_quad(window, gnr.x.into(), gnr.y.into(), 3.4 * self.zoom, palette.hull_dark);
                    }

                    // US STRYKER M1134 / DRAGOON: Compact station + elevated TOW-2 hammerhead mast/pod!
                    _ => {
                        let t_poly: [(f32, f32); 8] = [
                            (13.5, -5.6), (13.5, 5.6), (6.0, 11.2), (-11.0, 11.2),
                            (-13.8, 7.6), (-13.8, -7.6), (-11.0, -11.2), (6.0, -11.2),
                        ];
                        self.fill_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                        self.stroke_rot_poly(window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.4, hex_hsla(0x0f172a, 0.92));

                        // Unmistakable Stryker M1134 elevated TOW-2 twin-tube hammerhead mast/pod!
                        // Central armored elevation pedestal mast
                        self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -5.5, -3.6, 8.5, 7.2, turret_lift - 1.6, palette.hull_dark);
                        self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -5.5, -3.6, 8.5, 7.2, turret_lift - 1.6, 1.0, hex_hsla(0x0f172a, 0.9));
                        // Elevated twin-tube hammerhead TOW-2 armored launcher box (right side of mast)
                        self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -8.5, 4.2, 21.5, 9.2, turret_lift - 3.0, hex_hsla(0x1e293b, 0.99));
                        self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -8.5, 4.2, 21.5, 9.2, turret_lift - 3.0, 1.3, pod_trim);
                        // Twin protruding TOW-2 launch tubes
                        self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 11.0, 5.2, 3.6, 2.8, turret_lift - 3.0, tip_col);
                        self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 11.0, 9.6, 3.6, 2.8, turret_lift - 3.0, tip_col);
                        // Armored ITAS thermal targeting pod on left side of hammerhead mast
                        self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -3.5, -11.8, 12.5, 6.2, turret_lift - 2.6, hex_hsla(0x0f172a, 0.96));
                        self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -3.5, -11.8, 12.5, 6.2, turret_lift - 2.6, 1.0, hex_hsla(0x38bdf8, 0.8));
                    }
                }
            }
        }
    }
}
