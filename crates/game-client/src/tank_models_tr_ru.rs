use game_core::protocol::{TankModelId, TankSnapshot};
use gpui::{px, Hsla, PathBuilder, Pixels, Point, Window};

use super::{fill_screen_circle_quad, hex_hsla, stroke_screen_circle_quad, Canvas25D, TankPalette};

const INK_HEX: u32 = 0x0d1217;

#[inline]
fn ink(alpha: f32) -> Hsla {
    hex_hsla(INK_HEX, alpha)
}

#[allow(clippy::too_many_arguments)]
fn fill_poly_rot(
    c: &Canvas25D,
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
        pts.push(c.w2s_rot(cx, cy, angle, lx, ly, y_lift));
    }
    c.fill_poly(window, &pts, color);
}

#[allow(clippy::too_many_arguments)]
fn stroke_poly_rot(
    c: &Canvas25D,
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
        pts.push(c.w2s_rot(cx, cy, angle, lx, ly, y_lift));
    }
    c.stroke_poly(window, &pts, width, color);
}

/// Draws the extruded 2.5D side-wall shadow layer under a hull or turret polygon,
/// then fills the main upper deck surface (caller strokes crisp ink outline after camo).
#[allow(clippy::too_many_arguments)]
fn draw_extruded_base(
    c: &Canvas25D,
    window: &mut Window,
    cx: f32,
    cy: f32,
    angle: f32,
    pts: &[(f32, f32)],
    lift: f32,
    extrude: f32,
    wall_col: Hsla,
    top_col: Hsla,
) {
    fill_poly_rot(c, window, cx, cy, angle, pts, lift + extrude, wall_col);
    stroke_poly_rot(c, window, cx, cy, angle, pts, lift + extrude, 1.5, ink(0.95));
    fill_poly_rot(c, window, cx, cy, angle, pts, lift, top_col);
}

#[allow(clippy::too_many_arguments)]
fn draw_hatch(
    c: &Canvas25D,
    window: &mut Window,
    cx: f32,
    cy: f32,
    angle: f32,
    lx: f32,
    ly: f32,
    lift: f32,
    radius: f32,
    fill_col: Hsla,
    ring_col: Hsla,
) {
    let p = c.w2s_rot(cx, cy, angle, lx, ly, lift);
    let sx: f32 = p.x.into();
    let sy: f32 = p.y.into();
    let r = radius * c.zoom;
    fill_screen_circle_quad(window, sx, sy, r, fill_col);
    stroke_screen_circle_quad(window, sx, sy, r, (1.35 * c.zoom).max(1.0), ring_col);
}

#[allow(clippy::too_many_arguments)]
fn draw_soviet_fuel_drums(
    c: &Canvas25D,
    window: &mut Window,
    tank: &TankSnapshot,
    vhx: f32,
    hull_lift: f32,
    drum_col: Hsla,
    hi_col: Hsla,
) {
    for &dy in &[-12.2_f32, 1.2_f32] {
        // Extruded underside
        c.fill_rot_rect(
            window,
            tank.x,
            tank.y,
            tank.hull_angle,
            -vhx - 3.6,
            dy,
            5.6,
            11.0,
            hull_lift + 1.8,
            ink(0.75),
        );
        // Main cylinder body
        c.fill_rot_rect(
            window,
            tank.x,
            tank.y,
            tank.hull_angle,
            -vhx - 3.6,
            dy,
            5.6,
            11.0,
            hull_lift,
            drum_col,
        );
        // Specular cylinder ridge highlight
        c.fill_rot_rect(
            window,
            tank.x,
            tank.y,
            tank.hull_angle,
            -vhx - 2.3,
            dy + 1.0,
            2.1,
            9.0,
            hull_lift,
            hi_col,
        );
        c.stroke_rot_rect(
            window,
            tank.x,
            tank.y,
            tank.hull_angle,
            -vhx - 3.6,
            dy,
            5.6,
            11.0,
            hull_lift,
            1.35,
            ink(0.96),
        );
        // Mounting straps
        c.fill_rot_rect(
            window,
            tank.x,
            tank.y,
            tank.hull_angle,
            -vhx - 3.6,
            dy + 2.4,
            5.6,
            1.1,
            hull_lift,
            ink(0.85),
        );
        c.fill_rot_rect(
            window,
            tank.x,
            tank.y,
            tank.hull_angle,
            -vhx - 3.6,
            dy + 7.4,
            5.6,
            1.1,
            hull_lift,
            ink(0.85),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_rcws_pod(
    c: &Canvas25D,
    window: &mut Window,
    tank: &TankSnapshot,
    rx: f32,
    ry: f32,
    turret_lift: f32,
    accent: Hsla,
) {
    let lift = turret_lift - 1.6;
    // Base pedestal shadow
    c.fill_rot_rect(
        window,
        tank.x,
        tank.y,
        tank.turret_angle,
        rx - 3.6,
        ry - 3.3,
        7.2,
        6.6,
        lift + 1.6,
        ink(0.85),
    );
    // RCWS armored housing
    c.fill_rot_rect(
        window,
        tank.x,
        tank.y,
        tank.turret_angle,
        rx - 3.6,
        ry - 3.3,
        7.2,
        6.6,
        lift,
        hex_hsla(0x28323e, 0.98),
    );
    c.stroke_rot_rect(
        window,
        tank.x,
        tank.y,
        tank.turret_angle,
        rx - 3.6,
        ry - 3.3,
        7.2,
        6.6,
        lift,
        1.25,
        ink(0.96),
    );
    // Electro-optical sensor lens
    c.fill_rot_rect(
        window,
        tank.x,
        tank.y,
        tank.turret_angle,
        rx + 1.2,
        ry - 2.3,
        1.8,
        2.0,
        lift,
        accent.opacity(0.9),
    );
    // Remote 12.7mm MG barrel
    c.fill_rot_rect(
        window,
        tank.x,
        tank.y,
        tank.turret_angle,
        rx + 3.0,
        ry - 0.7,
        10.5,
        2.0,
        lift,
        hex_hsla(0x161c24, 1.0),
    );
    c.stroke_rot_rect(
        window,
        tank.x,
        tank.y,
        tank.turret_angle,
        rx + 3.0,
        ry - 0.7,
        10.5,
        2.0,
        lift,
        0.9,
        ink(0.95),
    );
}

/// Iconic Berezhok twin red-tipped Kornet ATGM launcher pods mounted on BOTH turret flanks.
#[allow(clippy::too_many_arguments)]
fn draw_kornet_pods(
    c: &Canvas25D,
    window: &mut Window,
    tank: &TankSnapshot,
    tc: f32,
    ts: f32,
    turret_lift: f32,
) {
    let lift = turret_lift - 1.2;
    let mut pod_pb = PathBuilder::fill();
    let mut tip_pb = PathBuilder::fill();

    for &side_y in &[-15.8_f32, 10.6_f32] {
        // Side mount bracket
        c.fill_rot_rect(
            window,
            tank.x,
            tank.y,
            tank.turret_angle,
            -5.0,
            if side_y < 0.0 { side_y + 4.4 } else { side_y - 2.2 },
            7.5,
            2.8,
            lift + 1.0,
            hex_hsla(0x1f2730, 0.96),
        );
        // Twin stacked/paired Kornet launch tubes
        for &dy in &[0.0_f32, 2.7_f32] {
            c.push_rot_rect_to_builder(
                &mut pod_pb,
                tank.x,
                tank.y,
                tc,
                ts,
                -8.5,
                side_y + dy,
                14.5,
                2.5,
                lift,
            );
            // Unmistakable bright red/crimson Kornet nose cap!
            c.push_rot_rect_to_builder(
                &mut tip_pb,
                tank.x,
                tank.y,
                tc,
                ts,
                5.4,
                side_y + dy + 0.1,
                2.7,
                2.3,
                lift,
            );
        }
    }
    if let Ok(path) = pod_pb.build() {
        window.paint_path(path, hex_hsla(0x364236, 1.0));
    }
    if let Ok(path) = tip_pb.build() {
        window.paint_path(path, hex_hsla(0xdc2626, 1.0));
    }
    // Crisp ink outlines around both twin-tube pods
    for &side_y in &[-15.8_f32, 10.6_f32] {
        c.stroke_rot_rect(
            window,
            tank.x,
            tank.y,
            tank.turret_angle,
            -8.5,
            side_y,
            16.6,
            5.2,
            lift,
            1.3,
            ink(0.96),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_smoke_dischargers(
    c: &Canvas25D,
    window: &mut Window,
    tank: &TankSnapshot,
    tc: f32,
    ts: f32,
    sx: f32,
    sy_abs: f32,
    turret_lift: f32,
) {
    let mut pb = PathBuilder::fill();
    for &sign in &[-1.0_f32, 1.0_f32] {
        let y0 = if sign < 0.0 { -sy_abs - 2.6 } else { sy_abs };
        c.push_rot_rect_to_builder(&mut pb, tank.x, tank.y, tc, ts, sx, y0, 4.8, 2.6, turret_lift);
    }
    if let Ok(path) = pb.build() {
        window.paint_path(path, hex_hsla(0x1f2731, 0.96));
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_tsk_camo_hull(
    c: &Canvas25D,
    window: &mut Window,
    tank: &TankSnapshot,
    hull_lift: f32,
    brown: Hsla,
    dark: Hsla,
) {
    fill_poly_rot(
        c,
        window,
        tank.x,
        tank.y,
        tank.hull_angle,
        &[(5.0, -15.5), (24.0, -13.5), (19.5, 1.5), (3.0, -2.5)],
        hull_lift,
        brown,
    );
    fill_poly_rot(
        c,
        window,
        tank.x,
        tank.y,
        tank.hull_angle,
        &[(-26.0, 2.5), (-7.0, 1.0), (-4.0, 15.0), (-27.0, 14.0)],
        hull_lift,
        brown,
    );
    fill_poly_rot(
        c,
        window,
        tank.x,
        tank.y,
        tank.hull_angle,
        &[(-11.0, -15.5), (4.5, -14.5), (0.5, 6.5), (-14.0, 3.0)],
        hull_lift,
        dark,
    );
    fill_poly_rot(
        c,
        window,
        tank.x,
        tank.y,
        tank.hull_angle,
        &[(14.0, 3.5), (28.5, 5.5), (25.0, 15.0), (12.0, 14.0)],
        hull_lift,
        dark,
    );
}

impl Canvas25D {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_hull_tr_ru(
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
        match tank.tank_model {
            // =================================================================
            // TR 1: M48A5T2 — Rounded cast boat-nose hull, fenders, 6 louvers
            // =================================================================
            TankModelId::TrM48A5T2 => {
                // Exposed fenders with stowage boxes
                let mut fender_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(
                    &mut fender_pb, tank.x, tank.y, hc, hs,
                    -vhx + 2.0, -vhy + 0.8, vhx * 1.62, 5.2, hull_lift + 1.6,
                );
                self.push_rot_rect_to_builder(
                    &mut fender_pb, tank.x, tank.y, hc, hs,
                    -vhx + 2.0, vhy - 6.0, vhx * 1.62, 5.2, hull_lift + 1.6,
                );
                if let Ok(path) = fender_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 2.0, -vhy + 0.8, vhx * 1.62, 5.2, hull_lift + 1.6, 1.2, ink(0.9));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 2.0, vhy - 6.0, vhx * 1.62, 5.2, hull_lift + 1.6, 1.2, ink(0.9));

                // Cast rounded boat-nose hull
                let hull_poly: [(f32, f32); 10] = [
                    (vhx + 1.2, -7.2),
                    (vhx + 1.2, 7.2),
                    (vhx - 5.2, vhy - 6.8),
                    (vhx - 13.5, vhy - 5.2),
                    (-vhx + 3.0, vhy - 5.2),
                    (-vhx + 1.0, vhy - 8.4),
                    (-vhx + 1.0, -vhy + 8.4),
                    (-vhx + 3.0, -vhy + 5.2),
                    (vhx - 13.5, -vhy + 5.2),
                    (vhx - 5.2, -vhy + 6.8),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &hull_poly, hull_lift, 2.6, palette.hull_dark, palette.hull_main,
                );
                if realistic_paint {
                    paint_tsk_camo_hull(self, window, tank, hull_lift, hex_hsla(0x6e5f40, 0.55), hex_hsla(0x283022, 0.45));
                }
                // Cast glacis bevel highlight
                fill_poly_rot(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &[(vhx - 0.6, -6.8), (vhx - 0.6, 6.8), (vhx - 12.5, 12.2), (vhx - 12.5, -12.2)],
                    hull_lift, palette.hull_top.opacity(0.48),
                );
                stroke_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.6, ink(0.96));
                // Central circular driver hatch
                draw_hatch(self, window, tank.x, tank.y, tank.hull_angle, vhx - 14.0, 0.0, hull_lift, 3.6, palette.hull_dark, ink(0.92));
                // 6-panel twin rear engine deck louvers
                let mut deck_pb = PathBuilder::fill();
                for &dx in &[-vhx + 4.5, -vhx + 11.2, -vhx + 17.9] {
                    self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, dx, -13.2, 5.2, 11.0, hull_lift);
                    self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, dx, 2.2, 5.2, 11.0, hull_lift);
                }
                if let Ok(path) = deck_pb.build() {
                    window.paint_path(path, hex_hsla(0x141a22, 0.88));
                }
            }

            // =================================================================
            // TR 2: M60A3 TTS — Straight sloped M60 glacis, fender boxes, louvers
            // =================================================================
            TankModelId::TrM60A3Tts => {
                let mut fender_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(
                    &mut fender_pb, tank.x, tank.y, hc, hs,
                    -vhx + 2.0, -vhy + 0.6, vhx * 1.72, 5.4, hull_lift + 1.6,
                );
                self.push_rot_rect_to_builder(
                    &mut fender_pb, tank.x, tank.y, hc, hs,
                    -vhx + 2.0, vhy - 6.0, vhx * 1.72, 5.4, hull_lift + 1.6,
                );
                if let Ok(path) = fender_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 2.0, -vhy + 0.6, vhx * 1.72, 5.4, hull_lift + 1.6, 1.2, ink(0.9));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 2.0, vhy - 6.0, vhx * 1.72, 5.4, hull_lift + 1.6, 1.2, ink(0.9));

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 0.6, -vhy + 7.0),
                    (vhx + 0.6, vhy - 7.0),
                    (vhx - 6.0, vhy - 5.0),
                    (-vhx + 2.4, vhy - 5.0),
                    (-vhx + 1.0, vhy - 7.8),
                    (-vhx + 1.0, -vhy + 7.8),
                    (-vhx + 2.4, -vhy + 5.0),
                    (vhx - 6.0, -vhy + 5.0),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &hull_poly, hull_lift, 2.6, palette.hull_dark, palette.hull_main,
                );
                if realistic_paint {
                    paint_tsk_camo_hull(self, window, tank, hull_lift, hex_hsla(0x6d5c3d, 0.58), hex_hsla(0x232b1e, 0.52));
                }
                // Straight sloped front glacis plate highlight + crease line
                self.fill_rot_rect(
                    window, tank.x, tank.y, tank.hull_angle,
                    vhx - 12.8, -vhy + 7.2, 12.2, vhy * 2.0 - 14.4, hull_lift, palette.hull_top.opacity(0.46),
                );
                self.stroke_rot_rect(
                    window, tank.x, tank.y, tank.hull_angle,
                    vhx - 12.8, -vhy + 7.2, 12.2, vhy * 2.0 - 14.4, hull_lift, 1.0, ink(0.65),
                );
                stroke_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.6, ink(0.96));
                // Rectangular central driver hatch + periscope strip
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.5, -3.6, 5.8, 7.2, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.5, -3.6, 5.8, 7.2, hull_lift, 1.1, ink(0.92));
                // 6-panel rear engine louvers
                let mut deck_pb = PathBuilder::fill();
                for &dx in &[-vhx + 4.5, -vhx + 11.2, -vhx + 17.9] {
                    self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, dx, -13.2, 5.2, 11.0, hull_lift);
                    self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, dx, 2.2, 5.2, 11.0, hull_lift);
                }
                if let Ok(path) = deck_pb.build() {
                    window.paint_path(path, hex_hsla(0x141a22, 0.88));
                }
            }

            // =================================================================
            // TR 3: Leopard 1A3 — Sloped NATO hull, 2-tone camo, twin fans
            // =================================================================
            TankModelId::TrLeopard1A3 => {
                // Sleek armored side skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.5, -vhy - 0.5, vhx * 1.92, 5.0, hull_lift + 1.4);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.5, vhy - 4.5, vhx * 1.92, 5.0, hull_lift + 1.4);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.4, -vhy + 5.6),
                    (vhx + 1.4, vhy - 5.6),
                    (vhx - 6.0, vhy - 3.6),
                    (-vhx + 1.8, vhy - 3.6),
                    (-vhx + 0.5, vhy - 6.2),
                    (-vhx + 0.5, -vhy + 6.2),
                    (-vhx + 1.8, -vhy + 3.6),
                    (vhx - 6.0, -vhy + 3.6),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &hull_poly, hull_lift, 2.6, palette.hull_dark, palette.hull_main,
                );
                if realistic_paint {
                    // 2-tone NATO olive + dark charcoal green bands
                    paint_tsk_camo_hull(self, window, tank, hull_lift, hex_hsla(0x2d3a27, 0.72), hex_hsla(0x1a2018, 0.68));
                }
                // Sloped front glacis highlight + spare track rack strip
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.0, -vhy + 5.6, 13.5, vhy * 2.0 - 11.2, hull_lift, palette.hull_top.opacity(0.42));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 6.5, -9.5, 3.4, 19.0, hull_lift, hex_hsla(0x1d232a, 0.92));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.6, ink(0.96));
                // Right-front driver hatch
                draw_hatch(self, window, tank.x, tank.y, tank.hull_angle, vhx - 15.5, 8.2, hull_lift, 3.4, palette.hull_dark, ink(0.92));
                // Twin circular Leopard rear radiator fans + louver grilles
                for &fy in &[-7.5_f32, 7.5_f32] {
                    draw_hatch(self, window, tank.x, tank.y, tank.hull_angle, -vhx + 11.5, fy, hull_lift, 5.6, hex_hsla(0x161d26, 0.92), hex_hsla(0x475569, 0.78));
                }
                let mut grille_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut grille_pb, tank.x, tank.y, hc, hs, -vhx + 19.5, -13.0, 5.2, 26.0, hull_lift);
                if let Ok(path) = grille_pb.build() {
                    window.paint_path(path, hex_hsla(0x141a22, 0.86));
                }
            }

            // =================================================================
            // TR 4: ACV-15 (AİC) — Tall boxy olive-tan APC/IFV hull + sloped bow
            // =================================================================
            TankModelId::TrAcv15Aic => {
                // Spaced laminate armor flank panels
                let mut side_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut side_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, -vhy - 0.6, vhx * 1.84, 4.4, hull_lift + 1.8);
                self.push_rot_rect_to_builder(&mut side_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, vhy - 3.8, vhx * 1.84, 4.4, hull_lift + 1.8);
                if let Ok(path) = side_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                // Tall boxy IFV hull with sharply angled nose
                let hull_poly: [(f32, f32); 8] = [
                    (vhx - 0.5, -vhy + 6.4),
                    (vhx - 0.5, vhy - 6.4),
                    (vhx - 7.5, vhy - 3.2),
                    (-vhx + 2.0, vhy - 3.2),
                    (-vhx + 1.2, vhy - 4.8),
                    (-vhx + 1.2, -vhy + 4.8),
                    (-vhx + 2.0, -vhy + 3.2),
                    (vhx - 7.5, -vhy + 3.2),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &hull_poly, hull_lift - 0.8, 3.2, palette.hull_dark, palette.hull_main,
                );
                if realistic_paint {
                    paint_tsk_camo_hull(self, window, tank, hull_lift - 0.8, hex_hsla(0x524834, 0.65), hex_hsla(0x283223, 0.58));
                }
                // Steep front glacis plate + trim vane bar
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.0, -vhy + 6.4, 10.5, vhy * 2.0 - 12.8, hull_lift - 0.8, palette.hull_top.opacity(0.50));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 2.6, -vhy + 7.2, 2.0, vhy * 2.0 - 14.4, hull_lift - 0.8, hex_hsla(0x1f2730, 0.92));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift - 0.8, 1.65, ink(0.96));
                // Left-front driver hatch + right-front engine louver grille
                draw_hatch(self, window, tank.x, tank.y, tank.hull_angle, vhx - 15.0, -8.0, hull_lift - 0.8, 3.5, palette.hull_dark, ink(0.92));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 18.5, 3.5, 9.5, 9.5, hull_lift - 0.8, hex_hsla(0x161d26, 0.90));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 18.5, 3.5, 9.5, 9.5, hull_lift - 0.8, 1.0, ink(0.9));
                // Rear squad roof hatch + side vision ports
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 6.0, -9.5, 11.0, 19.0, hull_lift - 0.8, palette.hull_top.opacity(0.32));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 6.0, -9.5, 11.0, 19.0, hull_lift - 0.8, 1.2, ink(0.88));
            }

            // =================================================================
            // TR 5: M60TM — Slatted/reactive side skirts + Sabra composite glacis
            // =================================================================
            TankModelId::TrM60Tm => {
                // Heavy segmented reactive/modular side skirts
                let mut skirt_pb = PathBuilder::fill();
                for i in 0..6 {
                    let sx = -vhx + 2.0 + i as f32 * ((vhx * 2.0 - 5.0) / 6.0);
                    let sw = (vhx * 2.0 - 5.0) / 6.0 - 1.2;
                    self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, sx, -vhy - 1.0, sw, 5.8, hull_lift + 1.4);
                    self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, sx, vhy - 4.8, sw, 5.8, hull_lift + 1.4);
                }
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 2.0, -vhy - 1.0, vhx * 2.0 - 5.0, 5.8, hull_lift + 1.4, 1.3, ink(0.95));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 2.0, vhy - 4.8, vhx * 2.0 - 5.0, 5.8, hull_lift + 1.4, 1.3, ink(0.95));

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.0, -vhy + 5.4),
                    (vhx + 1.0, vhy - 5.4),
                    (vhx - 4.5, vhy - 3.6),
                    (-vhx + 2.0, vhy - 3.6),
                    (-vhx + 1.0, vhy - 6.0),
                    (-vhx + 1.0, -vhy + 6.0),
                    (-vhx + 2.0, -vhy + 3.6),
                    (vhx - 4.5, -vhy + 3.6),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &hull_poly, hull_lift, 2.6, palette.hull_dark, palette.hull_main,
                );
                if realistic_paint {
                    paint_tsk_camo_hull(self, window, tank, hull_lift, hex_hsla(0x5d5239, 0.56), hex_hsla(0x1f271c, 0.52));
                }
                // Heavy bolt-on Sabra composite front glacis armor pack
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.5, -vhy + 6.0, 12.5, vhy * 2.0 - 12.0, hull_lift - 0.5, palette.hull_top.opacity(0.62));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.5, -vhy + 6.0, 12.5, vhy * 2.0 - 12.0, hull_lift - 0.5, 1.3, ink(0.95));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.65, ink(0.96));
                // Rear engine louvers
                let mut deck_pb = PathBuilder::fill();
                for &dx in &[-vhx + 4.5, -vhx + 11.2, -vhx + 17.9] {
                    self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, dx, -13.0, 5.2, 10.8, hull_lift);
                    self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, dx, 2.2, 5.2, 10.8, hull_lift);
                }
                if let Ok(path) = deck_pb.build() {
                    window.paint_path(path, hex_hsla(0x141a22, 0.88));
                }
            }

            // =================================================================
            // TR 6: Leopard 2A4 — Bold dark camo bands, heavy skirts, wide deck
            // =================================================================
            TankModelId::TrLeopard2A4 => {
                // Heavy segmented composite side skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 1.0, vhx * 2.0 - 2.0, 5.6, hull_lift + 1.4);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 4.6, vhx * 2.0 - 2.0, 5.6, hull_lift + 1.4);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, -vhy - 1.0, vhx * 2.0 - 2.0, 5.6, hull_lift + 1.4, 1.3, ink(0.95));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, vhy - 4.6, vhx * 2.0 - 2.0, 5.6, hull_lift + 1.4, 1.3, ink(0.95));

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.2, -vhy + 4.4),
                    (vhx + 1.2, vhy - 4.4),
                    (vhx - 3.0, vhy - 3.2),
                    (-vhx + 1.5, vhy - 3.2),
                    (-vhx + 0.5, vhy - 5.2),
                    (-vhx + 0.5, -vhy + 5.2),
                    (-vhx + 1.5, -vhy + 3.2),
                    (vhx - 3.0, -vhy + 3.2),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &hull_poly, hull_lift, 2.6, palette.hull_dark, palette.hull_main,
                );
                if realistic_paint {
                    // Bold NATO dark charcoal + earth-brown camo bands
                    paint_tsk_camo_hull(self, window, tank, hull_lift, hex_hsla(0x4b3b28, 0.72), hex_hsla(0x181e17, 0.78));
                }
                // Flat sloped front glacis highlight
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 13.5, -vhy + 4.8, 13.0, vhy * 2.0 - 9.6, hull_lift, palette.hull_top.opacity(0.42));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.65, ink(0.96));
                // Right-front driver hatch
                draw_hatch(self, window, tank.x, tank.y, tank.hull_angle, vhx - 15.0, 8.8, hull_lift, 3.6, palette.hull_dark, ink(0.92));
                // Wide Leopard 2 twin cooling fan grilles + intake louvers
                for &fy in &[-8.5_f32, 8.5_f32] {
                    draw_hatch(self, window, tank.x, tank.y, tank.hull_angle, -vhx + 10.5, fy, hull_lift, 6.2, hex_hsla(0x161d26, 0.92), hex_hsla(0x475569, 0.8));
                }
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 19.0, -14.0, 5.5, 28.0, hull_lift, hex_hsla(0x141a22, 0.88));
            }

            // =================================================================
            // TR 7: Pars IV 8x8 — Splinter camo 8x8 hull + panoramic driver glass
            // =================================================================
            TankModelId::TrParsIv8x8 => {
                // Angular faceted 8x8 wheeled armored body
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 0.5, -vhy + 7.5),
                    (vhx + 0.5, vhy - 7.5),
                    (vhx - 8.5, vhy - 2.6),
                    (-vhx + 4.0, vhy - 2.6),
                    (-vhx + 0.5, vhy - 5.5),
                    (-vhx + 0.5, -vhy + 5.5),
                    (-vhx + 4.0, -vhy + 2.6),
                    (vhx - 8.5, -vhy + 2.6),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &hull_poly, hull_lift - 1.0, 3.0, palette.hull_dark, palette.hull_main,
                );
                if realistic_paint {
                    // Authentic Turkish tan-olive / brown splinter-blotch camo
                    fill_poly_rot(
                        self, window, tank.x, tank.y, tank.hull_angle,
                        &[(10.0, -14.0), (24.0, -11.0), (18.0, 2.0), (4.0, -4.0)],
                        hull_lift - 1.0, hex_hsla(0x8c7852, 0.82),
                    );
                    fill_poly_rot(
                        self, window, tank.x, tank.y, tank.hull_angle,
                        &[(-24.0, 2.0), (-6.0, -1.0), (-2.0, 14.0), (-25.0, 13.0)],
                        hull_lift - 1.0, hex_hsla(0x8c7852, 0.82),
                    );
                    fill_poly_rot(
                        self, window, tank.x, tank.y, tank.hull_angle,
                        &[(-12.0, -14.5), (3.0, -13.0), (-1.0, 4.0), (-16.0, 1.0)],
                        hull_lift - 1.0, hex_hsla(0x463d2d, 0.78),
                    );
                    fill_poly_rot(
                        self, window, tank.x, tank.y, tank.hull_angle,
                        &[(12.0, 4.0), (26.0, 6.0), (20.0, 14.5), (8.0, 13.5)],
                        hull_lift - 1.0, hex_hsla(0x463d2d, 0.78),
                    );
                }
                // Iconic PARS IV panoramic tinted front driver cabin glazing!
                let glass_poly: [(f32, f32); 4] = [
                    (vhx - 2.0, -vhy + 8.0),
                    (vhx - 2.0, vhy - 8.0),
                    (vhx - 8.8, vhy - 6.2),
                    (vhx - 8.8, -vhy + 6.2),
                ];
                fill_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &glass_poly, hull_lift - 1.0, hex_hsla(0x162436, 0.96));
                // Specular glass reflection band
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 6.0, -vhy + 9.0, 2.0, vhy * 2.0 - 18.0, hull_lift - 1.0, hex_hsla(0x67e8f9, 0.35));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &glass_poly, hull_lift - 1.0, 1.2, ink(0.95));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift - 1.0, 1.65, ink(0.96));
                // Mid-hull side engine louvers + rear troop hatches
                let mut louv_pb = PathBuilder::fill();
                for &lx in &[2.0_f32, 6.5, 11.0] {
                    self.push_rot_rect_to_builder(&mut louv_pb, tank.x, tank.y, hc, hs, lx, -vhy + 4.5, 3.0, 6.5, hull_lift - 1.0);
                    self.push_rot_rect_to_builder(&mut louv_pb, tank.x, tank.y, hc, hs, lx, vhy - 11.0, 3.0, 6.5, hull_lift - 1.0);
                }
                if let Ok(path) = louv_pb.build() {
                    window.paint_path(path, hex_hsla(0x141a22, 0.86));
                }
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.5, -10.0, 11.5, 20.0, hull_lift - 1.0, palette.hull_top.opacity(0.32));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.5, -10.0, 11.5, 20.0, hull_lift - 1.0, 1.15, ink(0.90));
            }

            // =================================================================
            // TR 8: Altay — Modern sculpted olive-tan hull + modular side skirts
            // =================================================================
            TankModelId::TrAltay => {
                // Forward thick composite side skirts + rear modular skirt panels
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, 4.0, -vhy - 1.2, vhx - 4.0, 6.2, hull_lift + 1.3);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, 4.0, vhy - 5.0, vhx - 4.0, 6.2, hull_lift + 1.3);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 0.6, vhx + 2.5, 5.2, hull_lift + 1.5);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 4.6, vhx + 2.5, 5.2, hull_lift + 1.5);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, -vhy - 1.0, vhx * 2.0 - 1.0, 5.8, hull_lift + 1.4, 1.3, ink(0.95));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, vhy - 4.8, vhx * 2.0 - 1.0, 5.8, hull_lift + 1.4, 1.3, ink(0.95));

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.8, -vhy + 5.0),
                    (vhx + 1.8, vhy - 5.0),
                    (vhx - 4.0, vhy - 3.2),
                    (-vhx + 1.2, vhy - 3.2),
                    (-vhx + 0.2, vhy - 5.6),
                    (-vhx + 0.2, -vhy + 5.6),
                    (-vhx + 1.2, -vhy + 3.2),
                    (vhx - 4.0, -vhy + 3.2),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &hull_poly, hull_lift, 2.7, palette.hull_dark, palette.hull_main,
                );
                // Sculpted modern glacis highlight + beveled edge
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.5, -vhy + 5.4, 14.5, vhy * 2.0 - 10.8, hull_lift, palette.hull_top.opacity(0.48));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.7, ink(0.96));
                // Center-right driver hatch + periscope block
                draw_hatch(self, window, tank.x, tank.y, tank.hull_angle, vhx - 15.5, 6.2, hull_lift, 3.6, palette.hull_dark, ink(0.92));
                // Modern rear engine deck with twin cooling fans + exhaust louver bands
                for &fy in &[-8.2_f32, 8.2_f32] {
                    draw_hatch(self, window, tank.x, tank.y, tank.hull_angle, -vhx + 10.5, fy, hull_lift, 5.8, hex_hsla(0x151c24, 0.92), hex_hsla(0x64748b, 0.72));
                }
                let mut deck_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, -vhx + 18.5, -14.0, 5.2, 12.5, hull_lift);
                self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, -vhx + 18.5, 1.5, 5.2, 12.5, hull_lift);
                if let Ok(path) = deck_pb.build() {
                    window.paint_path(path, hex_hsla(0x141a22, 0.88));
                }
            }

            // =================================================================
            // RU 1: T-55AM — Classic Soviet hull + BDD glacis + twin rear drums
            // =================================================================
            TankModelId::RuT55Am => {
                // Exposed fenders with external fuel cells on right
                let mut fender_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut fender_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, -vhy + 0.8, vhx * 1.78, 4.8, hull_lift + 1.5);
                self.push_rot_rect_to_builder(&mut fender_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, vhy - 5.6, vhx * 1.78, 4.8, hull_lift + 1.5);
                if let Ok(path) = fender_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 0.5, -vhy + 6.0),
                    (vhx + 0.5, vhy - 6.0),
                    (vhx - 5.0, vhy - 4.4),
                    (-vhx + 1.8, vhy - 4.4),
                    (-vhx + 0.8, vhy - 6.6),
                    (-vhx + 0.8, -vhy + 6.6),
                    (-vhx + 1.8, -vhy + 4.4),
                    (vhx - 5.0, -vhy + 4.4),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &hull_poly, hull_lift, 2.5, palette.hull_dark, palette.hull_main,
                );
                // Thick bolted BDD composite applique plate on front glacis
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.2, -vhy + 6.4, 11.2, vhy * 2.0 - 12.8, hull_lift - 0.4, palette.hull_top.opacity(0.56));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.2, -vhy + 6.4, 11.2, vhy * 2.0 - 12.8, hull_lift - 0.4, 1.25, ink(0.95));
                // Subtle Soviet tactical red star / guard stripe badge on glacis
                if realistic_paint {
                    self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 7.5, -2.0, 3.2, 4.0, hull_lift - 0.5, hex_hsla(0xb91c1c, 0.85));
                }
                stroke_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.6, ink(0.96));
                // Left-front driver hatch
                draw_hatch(self, window, tank.x, tank.y, tank.hull_angle, vhx - 15.0, -8.5, hull_lift, 3.4, palette.hull_dark, ink(0.92));
                // Rear engine deck louvers + circular fan
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, -12.5, 11.5, 25.0, hull_lift, hex_hsla(0x141a22, 0.86));
                draw_hatch(self, window, tank.x, tank.y, tank.hull_angle, -vhx + 10.2, 0.0, hull_lift, 5.2, hex_hsla(0x1f2731, 0.92), hex_hsla(0x475569, 0.72));
                // Iconic twin rear external cylindrical fuel drums!
                draw_soviet_fuel_drums(self, window, tank, vhx, hull_lift, palette.hull_main, palette.hull_top.opacity(0.65));
            }

            // =================================================================
            // RU 2: T-72A/B — Kontakt-1 ERA brick glacis + rubber skirts + drums
            // =================================================================
            TankModelId::RuT72Ab => {
                // Rubberized steel side skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.2, -vhy - 0.8, vhx * 1.94, 5.2, hull_lift + 1.4);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.2, vhy - 4.4, vhx * 1.94, 5.2, hull_lift + 1.4);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, hex_hsla(0x1e2524, 0.96));
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.2, -vhy - 0.8, vhx * 1.94, 5.2, hull_lift + 1.4, 1.25, ink(0.95));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.2, vhy - 4.4, vhx * 1.94, 5.2, hull_lift + 1.4, 1.25, ink(0.95));

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 0.8, -vhy + 5.0),
                    (vhx + 0.8, vhy - 5.0),
                    (vhx - 4.0, vhy - 3.6),
                    (-vhx + 1.5, vhy - 3.6),
                    (-vhx + 0.6, vhy - 5.8),
                    (-vhx + 0.6, -vhy + 5.8),
                    (-vhx + 1.5, -vhy + 3.6),
                    (vhx - 4.0, -vhy + 3.6),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &hull_poly, hull_lift, 2.6, palette.hull_dark, palette.hull_main,
                );
                // Crisp grid of Kontakt-1 ERA brick tiles across the sloped glacis!
                let mut era_pb = PathBuilder::fill();
                for row in 0..2 {
                    let bx = vhx - 6.2 - row as f32 * 5.6;
                    for col in 0..5 {
                        let by = -vhy + 6.4 + col as f32 * ((vhy * 2.0 - 13.8) / 5.0);
                        self.push_rot_rect_to_builder(&mut era_pb, tank.x, tank.y, hc, hs, bx, by, 4.4, 4.6, hull_lift - 0.4);
                    }
                }
                if let Ok(path) = era_pb.build() {
                    window.paint_path(path, palette.hull_top.opacity(0.76));
                }
                // Ink separator lines on ERA glacis
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.2, -vhy + 6.0, 10.8, vhy * 2.0 - 12.0, hull_lift - 0.4, 1.2, ink(0.92));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.65, ink(0.96));
                // Central driver hatch
                draw_hatch(self, window, tank.x, tank.y, tank.hull_angle, vhx - 15.0, 0.0, hull_lift, 3.2, palette.hull_dark, ink(0.92));
                // Rear T-72 radiator louver grille
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, -13.0, 12.0, 26.0, hull_lift, hex_hsla(0x141a22, 0.88));
                // Twin rear external fuel drums
                draw_soviet_fuel_drums(self, window, tank, vhx, hull_lift, palette.hull_main, palette.hull_top.opacity(0.65));
            }

            // =================================================================
            // RU 3: T-62M — Sleek low hull + BDD glacis block + rear fuel drums
            // =================================================================
            TankModelId::RuT62M => {
                // Low rubber mudguard fenders with stowage boxes
                let mut fender_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut fender_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, -vhy + 0.6, vhx * 1.82, 4.8, hull_lift + 1.5);
                self.push_rot_rect_to_builder(&mut fender_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, vhy - 5.4, vhx * 1.82, 4.8, hull_lift + 1.5);
                if let Ok(path) = fender_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.0, -vhy + 5.8),
                    (vhx + 1.0, vhy - 5.8),
                    (vhx - 5.5, vhy - 4.2),
                    (-vhx + 1.6, vhy - 4.2),
                    (-vhx + 0.6, vhy - 6.6),
                    (-vhx + 0.6, -vhy + 6.6),
                    (-vhx + 1.6, -vhy + 4.2),
                    (vhx - 5.5, -vhy + 4.2),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &hull_poly, hull_lift, 2.4, palette.hull_dark, palette.hull_main,
                );
                // Bolted BDD front glacis composite slab
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 13.0, -vhy + 6.2, 12.2, vhy * 2.0 - 12.4, hull_lift - 0.4, palette.hull_top.opacity(0.58));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 13.0, -vhy + 6.2, 12.2, vhy * 2.0 - 12.4, hull_lift - 0.4, 1.3, ink(0.95));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.6, ink(0.96));
                // Left-front driver hatch
                draw_hatch(self, window, tank.x, tank.y, tank.hull_angle, vhx - 15.8, -8.2, hull_lift, 3.4, palette.hull_dark, ink(0.92));
                // Rear engine louver deck
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, -12.5, 11.5, 25.0, hull_lift, hex_hsla(0x141a22, 0.88));
                // Twin rear external fuel drums
                draw_soviet_fuel_drums(self, window, tank, vhx, hull_lift, palette.hull_main, palette.hull_top.opacity(0.65));
            }

            // =================================================================
            // RU 4: BMP-2M (Berezhok) — Sharp sloped amphibious IFV hull
            // =================================================================
            TankModelId::RuBmp2m => {
                // Thin amphibious armored side skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, -vhy - 0.4, vhx * 1.84, 4.2, hull_lift + 1.5);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, vhy - 3.8, vhx * 1.84, 4.2, hull_lift + 1.5);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                // Sharp pointed amphibious BMP hull
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 2.5, -vhy + 8.5),
                    (vhx + 2.5, vhy - 8.5),
                    (vhx - 9.0, vhy - 3.0),
                    (-vhx + 2.5, vhy - 3.0),
                    (-vhx + 0.5, vhy - 5.2),
                    (-vhx + 0.5, -vhy + 5.2),
                    (-vhx + 2.5, -vhy + 3.0),
                    (vhx - 9.0, -vhy + 3.0),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &hull_poly, hull_lift, 2.3, palette.hull_dark, palette.hull_main,
                );
                // Ribbed sloped aluminum front glacis plate (iconic BMP-2 nose!)
                let glacis_poly: [(f32, f32); 4] = [
                    (vhx + 1.6, -vhy + 8.8),
                    (vhx + 1.6, vhy - 8.8),
                    (vhx - 13.5, vhy - 4.4),
                    (vhx - 13.5, -vhy + 4.4),
                ];
                fill_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &glacis_poly, hull_lift, palette.hull_top.opacity(0.48));
                // Transverse glacis stiffening ribs
                let mut rib_pb = PathBuilder::stroke(px((1.2 * self.zoom).max(0.8)));
                for &rx in &[vhx - 2.5, vhx - 6.0, vhx - 9.5] {
                    rib_pb.move_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, rx, -vhy + 8.5, hull_lift));
                    rib_pb.line_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, rx, vhy - 8.5, hull_lift));
                }
                if let Ok(path) = rib_pb.build() {
                    window.paint_path(path, ink(0.55));
                }
                stroke_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.6, ink(0.96));
                // Right-front engine grille + left-front inline driver/commander hatches
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 19.5, 2.2, 8.5, 9.5, hull_lift, hex_hsla(0x141a22, 0.90));
                draw_hatch(self, window, tank.x, tank.y, tank.hull_angle, vhx - 15.5, -7.8, hull_lift, 3.1, palette.hull_dark, ink(0.92));
                draw_hatch(self, window, tank.x, tank.y, tank.hull_angle, vhx - 22.5, -7.8, hull_lift, 2.8, palette.hull_dark, ink(0.92));
                // Twin rear troop roof hatches
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.5, -11.0, 9.5, 9.2, hull_lift, palette.hull_top.opacity(0.32));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.5, -11.0, 9.5, 9.2, hull_lift, 1.1, ink(0.88));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.5, 1.8, 9.5, 9.2, hull_lift, palette.hull_top.opacity(0.32));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.5, 1.8, 9.5, 9.2, hull_lift, 1.1, ink(0.88));
            }

            // =================================================================
            // RU 5: T-72B3M — Kontakt-5/Relikt side skirts + ERA glacis + deck
            // =================================================================
            TankModelId::RuT72B3M => {
                // Heavy Relikt/Kontakt-5 modular side skirt armor blocks
                let mut skirt_pb = PathBuilder::fill();
                for i in 0..5 {
                    let sx = -vhx + 4.5 + i as f32 * ((vhx * 2.0 - 7.0) / 5.0);
                    let sw = (vhx * 2.0 - 7.0) / 5.0 - 1.3;
                    self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, sx, -vhy - 1.2, sw, 6.0, hull_lift + 1.3);
                    self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, sx, vhy - 4.8, sw, 6.0, hull_lift + 1.3);
                }
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, -vhy - 1.2, vhx * 2.0 - 7.0, 6.0, hull_lift + 1.3, 1.35, ink(0.95));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, vhy - 4.8, vhx * 2.0 - 7.0, 6.0, hull_lift + 1.3, 1.35, ink(0.95));

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.0, -vhy + 4.8),
                    (vhx + 1.0, vhy - 4.8),
                    (vhx - 3.8, vhy - 3.4),
                    (-vhx + 1.4, vhy - 3.4),
                    (-vhx + 0.5, vhy - 5.6),
                    (-vhx + 0.5, -vhy + 5.6),
                    (-vhx + 1.4, -vhy + 3.4),
                    (vhx - 3.8, -vhy + 3.4),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &hull_poly, hull_lift, 2.6, palette.hull_dark, palette.hull_main,
                );
                // Heavy Kontakt-5 angular ERA plates on front glacis
                let mut era_pb = PathBuilder::fill();
                for col in 0..4 {
                    let by = -vhy + 6.2 + col as f32 * ((vhy * 2.0 - 13.4) / 4.0);
                    self.push_rot_rect_to_builder(&mut era_pb, tank.x, tank.y, hc, hs, vhx - 11.2, by, 10.2, 6.2, hull_lift - 0.5);
                }
                if let Ok(path) = era_pb.build() {
                    window.paint_path(path, palette.hull_top.opacity(0.68));
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 11.2, -vhy + 6.0, 10.2, vhy * 2.0 - 12.0, hull_lift - 0.5, 1.25, ink(0.94));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.65, ink(0.96));
                // Central driver hatch
                draw_hatch(self, window, tank.x, tank.y, tank.hull_angle, vhx - 15.0, 0.0, hull_lift, 3.2, palette.hull_dark, ink(0.92));
                // Rear engine deck louvers + rear unditching log/rack
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, -13.0, 12.5, 26.0, hull_lift, hex_hsla(0x141a22, 0.88));
                draw_soviet_fuel_drums(self, window, tank, vhx, hull_lift, palette.hull_dark, palette.hull_top.opacity(0.50));
            }

            // =================================================================
            // RU 6: T-80U — Olive + tan/ochre camo + rubber flaps + gas turbine
            // =================================================================
            TankModelId::RuT80U => {
                // Rubber side skirts with signature front rubber mudguard flaps
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.5, -vhy - 1.0, vhx * 1.94, 5.4, hull_lift + 1.4);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.5, vhy - 4.4, vhx * 1.94, 5.4, hull_lift + 1.4);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, hex_hsla(0x1a2022, 0.96));
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.5, -vhy - 1.0, vhx * 1.94, 5.4, hull_lift + 1.4, 1.3, ink(0.95));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.5, vhy - 4.4, vhx * 1.94, 5.4, hull_lift + 1.4, 1.3, ink(0.95));

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.2, -vhy + 4.8),
                    (vhx + 1.2, vhy - 4.8),
                    (vhx - 4.0, vhy - 3.4),
                    (-vhx + 1.2, vhy - 3.4),
                    (-vhx + 0.4, vhy - 5.6),
                    (-vhx + 0.4, -vhy + 5.6),
                    (-vhx + 1.2, -vhy + 3.4),
                    (vhx - 4.0, -vhy + 3.4),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &hull_poly, hull_lift, 2.6, palette.hull_dark, palette.hull_main,
                );
                // Authentic Russian olive + tan/ochre + dark charcoal 3-tone T-80U camo!
                if realistic_paint {
                    paint_tsk_camo_hull(self, window, tank, hull_lift, hex_hsla(0xb08f55, 0.82), hex_hsla(0x1c211b, 0.72));
                }
                // Front Kontakt-5 ERA bricks + front hanging black rubber splash apron
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 11.5, -vhy + 5.8, 9.8, vhy * 2.0 - 11.6, hull_lift - 0.4, palette.hull_top.opacity(0.62));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 11.5, -vhy + 5.8, 9.8, vhy * 2.0 - 11.6, hull_lift - 0.4, 1.25, ink(0.95));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 1.2, -vhy + 5.2, 2.8, vhy * 2.0 - 10.4, hull_lift + 0.5, hex_hsla(0x161b21, 0.96));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.65, ink(0.96));
                // Central driver hatch
                draw_hatch(self, window, tank.x, tank.y, tank.hull_angle, vhx - 15.0, 0.0, hull_lift, 3.2, palette.hull_dark, ink(0.92));
                // Iconic wide T-80U gas-turbine rear exhaust grille + twin intake slats!
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 2.0, -14.5, 6.2, 29.0, hull_lift, hex_hsla(0x11161d, 0.95));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 2.0, -14.5, 6.2, 29.0, hull_lift, 1.15, hex_hsla(0x64748b, 0.72));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 10.5, -13.5, 6.0, 27.0, hull_lift, hex_hsla(0x18202a, 0.88));
            }

            // =================================================================
            // RU 7: BTR-90 — Elongated boat-shaped amphibious 8x8 wheeled hull
            // =================================================================
            TankModelId::RuBtr90 => {
                // Elongated boat-shaped hull with pointed bow & tapered stern
                let hull_poly: [(f32, f32); 10] = [
                    (vhx + 3.0, -6.5),
                    (vhx + 3.0, 6.5),
                    (vhx - 8.5, vhy - 3.0),
                    (-vhx + 9.0, vhy - 3.0),
                    (-vhx + 1.0, vhy - 6.8),
                    (-vhx - 1.0, 6.0),
                    (-vhx - 1.0, -6.0),
                    (-vhx + 1.0, -vhy + 6.8),
                    (-vhx + 9.0, -vhy + 3.0),
                    (vhx - 8.5, -vhy + 3.0),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &hull_poly, hull_lift - 0.8, 2.8, palette.hull_dark, palette.hull_main,
                );
                // Sloped bow deck highlight + wave-breaker trim vane
                fill_poly_rot(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &[(vhx + 2.0, -6.0), (vhx + 2.0, 6.0), (vhx - 10.5, 13.5), (vhx - 10.5, -13.5)],
                    hull_lift - 0.8, palette.hull_top.opacity(0.45),
                );
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 1.2, -8.5, 2.4, 17.0, hull_lift - 1.0, hex_hsla(0x1f2730, 0.95));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift - 0.8, 1.65, ink(0.96));
                // Twin front armored driver/commander visors (left & right)
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.5, -9.8, 4.2, 6.8, hull_lift - 0.8, hex_hsla(0x162436, 0.96));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.5, -9.8, 4.2, 6.8, hull_lift - 0.8, 1.1, ink(0.94));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.5, 3.0, 4.2, 6.8, hull_lift - 0.8, hex_hsla(0x162436, 0.96));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 12.5, 3.0, 4.2, 6.8, hull_lift - 0.8, 1.1, ink(0.94));
                // Side firing ports along beveled hull flanks
                let mut port_pb = PathBuilder::fill();
                for &px_p in &[-10.0_f32, -2.0, 6.0] {
                    self.push_rot_rect_to_builder(&mut port_pb, tank.x, tank.y, hc, hs, px_p, -vhy + 3.6, 3.2, 2.0, hull_lift - 0.8);
                    self.push_rot_rect_to_builder(&mut port_pb, tank.x, tank.y, hc, hs, px_p, vhy - 5.6, 3.2, 2.0, hull_lift - 0.8);
                }
                if let Ok(path) = port_pb.build() {
                    window.paint_path(path, hex_hsla(0x11161d, 0.92));
                }
                // Rear engine louver deck + twin waterjet housings
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.5, -10.5, 11.0, 21.0, hull_lift - 0.8, hex_hsla(0x141a22, 0.88));
            }

            // =================================================================
            // RU 8: T-90M Proryv — Heavy Relikt side armor + modern hull
            // =================================================================
            TankModelId::RuT90MProryv => {
                // Heavy Relikt ERA side skirt blocks + rear slat cages
                let mut skirt_pb = PathBuilder::fill();
                for i in 0..5 {
                    let sx = -vhx + 5.0 + i as f32 * ((vhx * 2.0 - 7.0) / 5.0);
                    let sw = (vhx * 2.0 - 7.0) / 5.0 - 1.2;
                    self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, sx, -vhy - 1.4, sw, 6.4, hull_lift + 1.2);
                    self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, sx, vhy - 5.0, sw, 6.4, hull_lift + 1.2);
                }
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.0, -vhy - 1.4, vhx * 2.0 - 7.0, 6.4, hull_lift + 1.2, 1.35, ink(0.95));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 5.0, vhy - 5.0, vhx * 2.0 - 7.0, 6.4, hull_lift + 1.2, 1.35, ink(0.95));

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.4, -vhy + 4.8),
                    (vhx + 1.4, vhy - 4.8),
                    (vhx - 3.6, vhy - 3.4),
                    (-vhx + 1.2, vhy - 3.4),
                    (-vhx + 0.4, vhy - 5.8),
                    (-vhx + 0.4, -vhy + 5.8),
                    (-vhx + 1.2, -vhy + 3.4),
                    (vhx - 3.6, -vhy + 3.4),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &hull_poly, hull_lift, 2.7, palette.hull_dark, palette.hull_main,
                );
                // Thick sloped Relikt front glacis ERA modules
                let mut relikt_pb = PathBuilder::fill();
                for col in 0..4 {
                    let by = -vhy + 6.0 + col as f32 * ((vhy * 2.0 - 13.0) / 4.0);
                    self.push_rot_rect_to_builder(&mut relikt_pb, tank.x, tank.y, hc, hs, vhx - 11.8, by, 10.8, 6.4, hull_lift - 0.5);
                }
                if let Ok(path) = relikt_pb.build() {
                    window.paint_path(path, palette.hull_top.opacity(0.68));
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 11.8, -vhy + 5.8, 10.8, vhy * 2.0 - 11.6, hull_lift - 0.5, 1.3, ink(0.95));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.7, ink(0.96));
                // Central driver hatch
                draw_hatch(self, window, tank.x, tank.y, tank.hull_angle, vhx - 15.2, 0.0, hull_lift, 3.3, palette.hull_dark, ink(0.92));
                // Modern rear engine deck louvers + rear slat armor bar
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, -13.5, 12.5, 27.0, hull_lift, hex_hsla(0x141a22, 0.90));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 2.6, -13.0, 2.8, 26.0, hull_lift + 0.4, hex_hsla(0x1f2730, 0.95));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 2.6, -13.0, 2.8, 26.0, hull_lift + 0.4, 1.1, ink(0.94));
            }

            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_turret_tr_ru(
        &self,
        window: &mut Window,
        tank: &TankSnapshot,
        palette: &TankPalette,
        realistic_paint: bool,
        tc: f32,
        ts: f32,
        turret_lift: f32,
    ) {
        match tank.tank_model {
            // =================================================================
            // TR 1: M48A5T2 — Rounded dome Patton turret + M19 cupola + basket
            // =================================================================
            TankModelId::TrM48A5T2 => {
                // Rear wire bustle basket
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -24.0, -9.8, 5.8, 19.6, turret_lift + 1.0, hex_hsla(0x192028, 0.94));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -24.0, -9.8, 5.8, 19.6, turret_lift + 1.0, 1.25, ink(0.95));
                let t_poly: [(f32, f32); 10] = [
                    (17.5, -7.2), (17.5, 7.2), (11.2, 14.6), (1.0, 16.4), (-10.0, 14.4),
                    (-18.5, 8.8), (-18.5, -8.8), (-10.0, -14.4), (1.0, -16.4), (11.2, -14.6),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &t_poly, turret_lift, 2.6, palette.hull_dark, palette.turret,
                );
                // Dome roof highlight
                fill_poly_rot(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &[(11.0, -6.5), (11.0, 6.5), (2.0, 11.5), (-11.0, 8.0), (-11.0, -8.0), (2.0, -11.5)],
                    turret_lift, palette.hull_top.opacity(0.38),
                );
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.65, ink(0.96));
                // M19 Commander cupola (right) + pintle MG + loader hatch (left)
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -2.5, 5.8, turret_lift - 0.8, 6.5, palette.hull_dark, ink(0.96));
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -3.5, -6.0, turret_lift, 4.5, palette.hull_dark, ink(0.94));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 2.0, 4.8, 10.0, 1.9, turret_lift - 0.8, hex_hsla(0x161c24, 1.0));
                draw_smoke_dischargers(self, window, tank, tc, ts, 4.0, 14.8, turret_lift);
            }

            // =================================================================
            // TR 2: M60A3 TTS — Elongated needle-nose turret + xenon + cupola
            // =================================================================
            TankModelId::TrM60A3Tts => {
                // Rear bustle basket
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -26.0, -10.2, 6.5, 20.4, turret_lift + 1.0, hex_hsla(0x192028, 0.94));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -26.0, -10.2, 6.5, 20.4, turret_lift + 1.0, 1.25, ink(0.95));
                let t_poly: [(f32, f32); 12] = [
                    (21.2, -5.8), (21.2, 5.8), (15.5, 13.5), (6.5, 16.8), (-3.5, 16.0), (-14.5, 12.2),
                    (-20.0, 8.8), (-20.0, -8.8), (-14.5, -12.2), (-3.5, -16.0), (6.5, -16.8), (15.5, -13.5),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &t_poly, turret_lift, 2.7, palette.hull_dark, palette.turret,
                );
                fill_poly_rot(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &[(16.0, -4.5), (16.0, 4.5), (5.0, 11.2), (-13.0, 8.0), (-13.0, -8.0), (5.0, -11.2)],
                    turret_lift, palette.hull_top.opacity(0.36),
                );
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.65, ink(0.96));
                // AN/VSS-3 searchlight box over mantlet + TTS thermal sight housing
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 13.0, -4.4, 6.2, 5.0, turret_lift - 0.8, hex_hsla(0x1e293b, 0.96));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 13.0, -4.4, 6.2, 5.0, turret_lift - 0.8, 1.1, ink(0.95));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 18.4, -3.5, 1.3, 3.2, turret_lift - 0.8, hex_hsla(0xfef08a, 0.88));
                // M19 cupola + loader hatch
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -3.5, 5.8, turret_lift - 0.9, 6.8, palette.hull_dark, ink(0.96));
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -4.5, -6.2, turret_lift, 4.6, palette.hull_dark, ink(0.94));
                draw_smoke_dischargers(self, window, tank, tc, ts, 6.5, 15.6, turret_lift);
            }

            // =================================================================
            // TR 3: Leopard 1A3 — Angular welded spaced-armor turret + basket
            // =================================================================
            TankModelId::TrLeopard1A3 => {
                // Distinctive Leopard 1A3 rear bustle basket
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -26.5, -10.8, 6.8, 21.6, turret_lift + 0.8, hex_hsla(0x1a222b, 0.94));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -26.5, -10.8, 6.8, 21.6, turret_lift + 0.8, 1.3, ink(0.95));
                // Iconic angular welded spaced-armor Leopard 1A3 turret!
                let t_poly: [(f32, f32); 8] = [
                    (20.5, -6.2), (20.5, 6.2), (9.5, 16.5), (-13.0, 15.2),
                    (-20.2, 11.2), (-20.2, -11.2), (-13.0, -15.2), (9.5, -16.5),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &t_poly, turret_lift, 2.6, palette.hull_dark, palette.turret,
                );
                if realistic_paint {
                    fill_poly_rot(
                        self, window, tank.x, tank.y, tank.turret_angle,
                        &[(6.0, -15.0), (18.0, -6.5), (10.0, 4.0), (-4.0, -8.0)],
                        turret_lift, hex_hsla(0x1d261b, 0.65),
                    );
                }
                // Crisp welded cheek bevel highlights
                fill_poly_rot(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &[(19.5, -6.0), (9.5, -15.4), (3.0, -12.5), (13.0, -4.8)],
                    turret_lift, palette.hull_top.opacity(0.48),
                );
                fill_poly_rot(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &[(19.5, 6.0), (9.5, 15.4), (3.0, 12.5), (13.0, 4.8)],
                    turret_lift, palette.hull_top.opacity(0.48),
                );
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.65, ink(0.96));
                // Commander hatch (right) + loader hatch (left) + optical rangefinder ears
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -3.0, 6.2, turret_lift, 4.6, palette.hull_dark, ink(0.94));
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -3.0, -6.2, turret_lift, 4.4, palette.hull_dark, ink(0.94));
                draw_smoke_dischargers(self, window, tank, tc, ts, -6.0, 15.0, turret_lift);
            }

            // =================================================================
            // TR 4: ACV-15 (AİC) — Compact autocannon turret + side TOW pod
            // =================================================================
            TankModelId::TrAcv15Aic => {
                let t_poly: [(f32, f32); 8] = [
                    (12.0, -5.2), (12.0, 5.2), (6.5, 10.6), (-8.5, 10.6),
                    (-13.2, 7.2), (-13.2, -7.2), (-8.5, -10.6), (6.5, -10.6),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &t_poly, turret_lift - 0.6, 2.5, palette.hull_dark, palette.turret,
                );
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -7.0, -6.8, 12.5, 13.6, turret_lift - 0.6, palette.hull_top.opacity(0.38));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift - 0.6, 1.6, ink(0.96));
                // Commander cupola hatch + gunner sight
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -2.5, -2.5, turret_lift - 0.8, 4.4, palette.hull_dark, ink(0.94));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 4.5, 3.0, 4.4, 3.6, turret_lift - 0.8, hex_hsla(0x161f2b, 0.96));
                // Iconic right-side boxy TOW ATGM launcher pod!
                let pod_lift = turret_lift - 1.4;
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -6.5, 10.2, 13.5, 6.2, pod_lift + 1.5, ink(0.85));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -6.5, 10.2, 13.5, 6.2, pod_lift, palette.hull_dark);
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 5.2, 11.0, 2.0, 4.6, pod_lift, hex_hsla(0x94a3b8, 0.85));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -6.5, 10.2, 13.5, 6.2, pod_lift, 1.35, ink(0.96));
                draw_smoke_dischargers(self, window, tank, tc, ts, 1.5, 10.2, turret_lift - 0.6);
            }

            // =================================================================
            // TR 5: M60TM — Heavy faceted angular Sabra wedge turret + SARP RCWS
            // =================================================================
            TankModelId::TrM60Tm => {
                // Wide rear bustle stowage rack
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -27.5, -13.2, 7.2, 26.4, turret_lift + 0.9, hex_hsla(0x192028, 0.94));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -27.5, -13.2, 7.2, 26.4, turret_lift + 0.9, 1.3, ink(0.95));
                // Heavy faceted angular Sabra / M60TM composite wedge armor turret!
                let t_poly: [(f32, f32); 8] = [
                    (24.0, -6.2), (24.0, 6.2), (12.0, 18.2), (-14.5, 17.5),
                    (-20.8, 13.2), (-20.8, -13.2), (-14.5, -17.5), (12.0, -18.2),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &t_poly, turret_lift, 2.8, palette.hull_dark, palette.turret,
                );
                // Distinct modular composite cheek wedge armor panels
                let left_wedge: [(f32, f32); 4] = [(22.8, -6.0), (11.8, -17.0), (2.5, -14.8), (15.5, -5.0)];
                let right_wedge: [(f32, f32); 4] = [(22.8, 6.0), (11.8, 17.0), (2.5, 14.8), (15.5, 5.0)];
                fill_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &left_wedge, turret_lift, palette.hull_top.opacity(0.55));
                fill_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &right_wedge, turret_lift, palette.hull_top.opacity(0.55));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &left_wedge, turret_lift, 1.15, ink(0.85));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &right_wedge, turret_lift, 1.15, ink(0.85));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.7, ink(0.96));
                // Aselsan SARP RCWS on roof + loader hatch + gunner thermal sight
                draw_rcws_pod(self, window, tank, -4.0, 6.8, turret_lift, palette.accent);
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -4.5, -6.6, turret_lift, 4.8, palette.hull_dark, ink(0.95));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.5, 5.4, 5.8, 4.6, turret_lift, hex_hsla(0x121821, 0.96));
                draw_smoke_dischargers(self, window, tank, tc, ts, -5.0, 17.2, turret_lift);
            }

            // =================================================================
            // TR 6: Leopard 2A4 — Iconic flat-front boxy turret + recessed EMES-15
            // =================================================================
            TankModelId::TrLeopard2A4 => {
                // Iconic rectangular vertical flat-front boxy Leopard 2A4 turret!
                let t_poly: [(f32, f32); 8] = [
                    (20.5, -16.8),
                    (20.5, 4.5),
                    (15.2, 4.5),   // Recessed EMES-15 gunner sight cutout!
                    (15.2, 16.8),
                    (-24.8, 16.2),
                    (-25.8, 12.8),
                    (-25.8, -12.8),
                    (-24.8, -16.2),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &t_poly, turret_lift, 2.8, palette.hull_dark, palette.turret,
                );
                if realistic_paint {
                    fill_poly_rot(
                        self, window, tank.x, tank.y, tank.turret_angle,
                        &[(-18.0, -15.5), (8.0, -15.5), (2.0, 3.0), (-20.0, 0.0)],
                        turret_lift, hex_hsla(0x181f17, 0.72),
                    );
                    fill_poly_rot(
                        self, window, tank.x, tank.y, tank.turret_angle,
                        &[(-6.0, 4.0), (14.5, 5.0), (12.0, 15.8), (-10.0, 15.0)],
                        turret_lift, hex_hsla(0x4b3b28, 0.68),
                    );
                }
                // Rear bustle blow-off panel seam + top roof edge highlight
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -24.0, -13.5, 11.5, 27.0, turret_lift, palette.hull_top.opacity(0.28));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -24.0, -13.5, 11.5, 27.0, turret_lift, 1.15, ink(0.82));
                // Recessed EMES-15 optic lens housing inside cutout
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 15.5, 5.5, 4.2, 6.2, turret_lift, hex_hsla(0x121924, 0.96));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 15.5, 5.5, 4.2, 6.2, turret_lift, 1.1, ink(0.95));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.7, ink(0.96));
                // Dual roof hatches + flank smoke dischargers
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -3.5, 6.8, turret_lift, 4.8, palette.hull_dark, ink(0.95));
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -3.5, -6.8, turret_lift, 4.6, palette.hull_dark, ink(0.95));
                draw_smoke_dischargers(self, window, tank, tc, ts, -9.0, 16.0, turret_lift);
            }

            // =================================================================
            // TR 7: Pars IV 8x8 — Remote angular turret + boxy ATGM launcher
            // =================================================================
            TankModelId::TrParsIv8x8 => {
                // Compact angular remote-controlled turret
                let t_poly: [(f32, f32); 8] = [
                    (13.0, -5.0), (13.0, 5.0), (6.0, 11.2), (-9.5, 11.2),
                    (-14.0, 7.6), (-14.0, -7.6), (-9.5, -11.2), (6.0, -11.2),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &t_poly, turret_lift - 0.8, 2.5, palette.hull_dark, palette.turret,
                );
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -8.0, -7.0, 14.0, 14.0, turret_lift - 0.8, palette.hull_top.opacity(0.36));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift - 0.8, 1.6, ink(0.96));
                // Elevated panoramic electro-optical mast on left roof
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -2.5, -5.0, turret_lift - 1.4, 3.6, hex_hsla(0x1e293b, 0.98), ink(0.95));
                // Iconic boxy elevated twin-tube ATGM launcher pod on right flank!
                let pod_lift = turret_lift - 1.8;
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -7.0, 9.8, 15.0, 7.0, pod_lift + 1.6, ink(0.88));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -7.0, 9.8, 15.0, 7.0, pod_lift, palette.hull_dark);
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -5.5, 10.8, 11.5, 5.0, pod_lift, palette.hull_top.opacity(0.45));
                // Twin front missile tube caps
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 6.2, 10.6, 2.0, 2.4, pod_lift, hex_hsla(0xcbd5e1, 0.90));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 6.2, 13.6, 2.0, 2.4, pod_lift, hex_hsla(0xcbd5e1, 0.90));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -7.0, 9.8, 15.0, 7.0, pod_lift, 1.35, ink(0.96));
                draw_smoke_dischargers(self, window, tank, tc, ts, 0.5, 10.8, turret_lift - 0.8);
            }

            // =================================================================
            // TR 8: Altay — Elongated wedge-bustle turret + AKKOR APS + SARP RCWS
            // =================================================================
            TankModelId::TrAltay => {
                // Rear bustle storage rack
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -30.5, -13.5, 5.5, 27.0, turret_lift + 0.8, hex_hsla(0x1a222b, 0.94));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -30.5, -13.5, 5.5, 27.0, turret_lift + 0.8, 1.3, ink(0.95));
                // Elongated modern Altay wedge-bustle turret
                let t_poly: [(f32, f32); 8] = [
                    (24.5, -6.8), (24.5, 6.8), (11.0, 18.8), (-25.0, 16.8),
                    (-26.0, 13.5), (-26.0, -13.5), (-25.0, -16.8), (11.0, -18.8),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &t_poly, turret_lift, 2.8, palette.hull_dark, palette.turret,
                );
                // Angled cheek bevel highlights + twin rear blow-off panels
                fill_poly_rot(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &[(23.2, -6.5), (10.8, -17.6), (3.5, -15.2), (16.5, -5.5)],
                    turret_lift, palette.hull_top.opacity(0.52),
                );
                fill_poly_rot(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &[(23.2, 6.5), (10.8, 17.6), (3.5, 15.2), (16.5, 5.5)],
                    turret_lift, palette.hull_top.opacity(0.52),
                );
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -24.0, -13.5, 12.0, 12.2, turret_lift, palette.hull_top.opacity(0.34));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -24.0, -13.5, 12.0, 12.2, turret_lift, 1.1, ink(0.84));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -24.0, 1.3, 12.0, 12.2, turret_lift, palette.hull_top.opacity(0.34));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -24.0, 1.3, 12.0, 12.2, turret_lift, 1.1, ink(0.84));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.7, ink(0.96));

                // AKKOR Active Protection System (APS) radar/launcher pods on turret corners!
                let mut aps_pb = PathBuilder::fill();
                for &(ax, ay) in &[(9.0_f32, -17.2_f32), (9.0, 13.6), (-14.0, -16.2), (-14.0, 12.6)] {
                    self.push_rot_rect_to_builder(&mut aps_pb, tank.x, tank.y, tc, ts, ax, ay, 5.0, 3.6, turret_lift - 0.8);
                }
                if let Ok(path) = aps_pb.build() {
                    window.paint_path(path, hex_hsla(0x28323e, 0.98));
                }
                // Aselsan SARP RCWS + commander panoramic sight + loader hatch
                draw_rcws_pod(self, window, tank, -5.0, 7.2, turret_lift, palette.accent);
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -5.0, -6.8, turret_lift, 4.8, palette.hull_dark, ink(0.95));
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, 7.5, -7.5, turret_lift - 1.0, 3.3, hex_hsla(0x161f2b, 0.96), palette.accent.opacity(0.85));
            }

            // =================================================================
            // RU 1: T-55AM — Cast dome turret + thick BDD cheek brow armor
            // =================================================================
            TankModelId::RuT55Am => {
                // Classic hemispherical cast Soviet dome turret
                let t_poly: [(f32, f32); 12] = [
                    (17.5, -7.0), (17.5, 7.0), (12.0, 14.2), (3.0, 17.2), (-6.5, 16.5), (-14.5, 12.5),
                    (-18.5, 6.5), (-18.5, -6.5), (-14.5, -12.5), (-6.5, -16.5), (3.0, -17.2), (12.0, -14.2),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &t_poly, turret_lift, 2.5, palette.hull_dark, palette.turret,
                );
                fill_poly_rot(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &[(10.0, -6.5), (10.0, 6.5), (1.0, 11.2), (-10.0, 8.2), (-10.0, -8.2), (1.0, -11.2)],
                    turret_lift, palette.hull_top.opacity(0.36),
                );
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.65, ink(0.96));
                // Iconic thick curved BDD "eyebrow" composite cheek armor blocks!
                let left_bdd: [(f32, f32); 4] = [(18.5, -6.5), (13.0, -16.8), (6.0, -17.2), (12.0, -7.2)];
                let right_bdd: [(f32, f32); 4] = [(18.5, 6.5), (13.0, 16.8), (6.0, 17.2), (12.0, 7.2)];
                fill_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &left_bdd, turret_lift - 0.5, palette.hull_top.opacity(0.75));
                fill_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &right_bdd, turret_lift - 0.5, palette.hull_top.opacity(0.75));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &left_bdd, turret_lift - 0.5, 1.35, ink(0.96));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &right_bdd, turret_lift - 0.5, 1.35, ink(0.96));
                // Twin Soviet roof hatches + Luna IR searchlight
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -3.5, -6.2, turret_lift, 4.8, palette.hull_dark, ink(0.95));
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -3.5, 6.2, turret_lift, 4.6, palette.hull_dark, ink(0.95));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 14.5, 5.2, 4.0, 3.6, turret_lift - 0.4, hex_hsla(0x161d26, 0.96));
                draw_smoke_dischargers(self, window, tank, tc, ts, -5.0, 15.8, turret_lift);
            }

            // =================================================================
            // RU 2: T-72A/B — Cast dome turret festooned with Kontakt-1 ERA bricks
            // =================================================================
            TankModelId::RuT72Ab => {
                // Rear turret stowage box
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -21.5, -8.5, 4.2, 17.0, turret_lift + 0.8, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -21.5, -8.5, 4.2, 17.0, turret_lift + 0.8, 1.2, ink(0.94));
                let t_poly: [(f32, f32); 12] = [
                    (18.0, -7.2), (18.0, 7.2), (12.5, 15.2), (3.0, 17.8), (-7.0, 16.5), (-15.0, 12.2),
                    (-18.5, 6.8), (-18.5, -6.8), (-15.0, -12.2), (-7.0, -16.5), (3.0, -17.8), (12.5, -15.2),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &t_poly, turret_lift, 2.6, palette.hull_dark, palette.turret,
                );
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.65, ink(0.96));
                // V-arranged Kontakt-1 ERA brick tiles along both turret cheeks!
                let mut era_pb = PathBuilder::fill();
                for &(ex, ey) in &[
                    (14.5_f32, -11.5_f32), (10.0, -15.5), (4.5, -18.2), (-1.5, -18.4),
                    (14.5, 7.5), (10.0, 11.5), (4.5, 14.2), (-1.5, 14.4),
                ] {
                    self.push_rot_rect_to_builder(&mut era_pb, tank.x, tank.y, tc, ts, ex, ey, 4.6, 4.0, turret_lift - 0.6);
                }
                if let Ok(path) = era_pb.build() {
                    window.paint_path(path, palette.hull_top.opacity(0.80));
                }
                for &(ex, ey) in &[
                    (14.5_f32, -11.5_f32), (10.0, -15.5), (4.5, -18.2),
                    (14.5, 7.5), (10.0, 11.5), (4.5, 14.2),
                ] {
                    self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, ex, ey, 4.6, 4.0, turret_lift - 0.6, 1.0, ink(0.92));
                }
                // Commander cupola (right) with NSVT MG + gunner hatch (left)
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -3.5, 6.2, turret_lift - 0.4, 5.2, palette.hull_dark, ink(0.95));
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -3.5, -6.2, turret_lift, 4.6, palette.hull_dark, ink(0.95));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 1.0, 5.5, 10.0, 1.8, turret_lift - 0.6, hex_hsla(0x161c24, 1.0));
            }

            // =================================================================
            // RU 3: T-62M — Smooth cast dome turret + BDD brow + LRF over gun
            // =================================================================
            TankModelId::RuT62M => {
                let t_poly: [(f32, f32); 12] = [
                    (18.2, -6.8), (18.2, 6.8), (12.5, 14.8), (2.5, 17.6), (-7.5, 16.5), (-15.5, 12.0),
                    (-19.0, 6.2), (-19.0, -6.2), (-15.5, -12.0), (-7.5, -16.5), (2.5, -17.6), (12.5, -14.8),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &t_poly, turret_lift, 2.4, palette.hull_dark, palette.turret,
                );
                fill_poly_rot(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &[(11.0, -6.0), (11.0, 6.0), (1.0, 11.5), (-11.0, 8.2), (-11.0, -8.2), (1.0, -11.5)],
                    turret_lift, palette.hull_top.opacity(0.42),
                );
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.65, ink(0.96));
                // Prominent curved BDD "Brezhnev eyebrows" cheek composite blocks
                let left_bdd: [(f32, f32); 4] = [(19.0, -6.2), (13.2, -17.4), (5.5, -17.6), (12.2, -7.0)];
                let right_bdd: [(f32, f32); 4] = [(19.0, 6.2), (13.2, 17.4), (5.5, 17.6), (12.2, 7.0)];
                fill_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &left_bdd, turret_lift - 0.5, palette.hull_top.opacity(0.76));
                fill_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &right_bdd, turret_lift - 0.5, palette.hull_top.opacity(0.76));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &left_bdd, turret_lift - 0.5, 1.35, ink(0.96));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &right_bdd, turret_lift - 0.5, 1.35, ink(0.96));
                // Iconic KTD-2 laser rangefinder box mounted directly over gun mantlet
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 14.0, -2.6, 7.0, 5.2, turret_lift - 0.9, hex_hsla(0x28323e, 0.98));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 14.0, -2.6, 7.0, 5.2, turret_lift - 0.9, 1.15, ink(0.96));
                // Twin roof hatches
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -4.0, -6.2, turret_lift, 4.8, palette.hull_dark, ink(0.95));
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -4.0, 6.2, turret_lift, 4.6, palette.hull_dark, ink(0.95));
                draw_smoke_dischargers(self, window, tank, tc, ts, -5.5, 16.0, turret_lift);
            }

            // =================================================================
            // RU 4: BMP-2M (Berezhok) — Compact turret + twin red-tipped Kornets
            // =================================================================
            TankModelId::RuBmp2m => {
                let t_poly: [(f32, f32); 8] = [
                    (12.5, -5.2), (12.5, 5.2), (6.5, 11.4), (-8.0, 11.4),
                    (-13.0, 7.6), (-13.0, -7.6), (-8.0, -11.4), (6.5, -11.4),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &t_poly, turret_lift, 2.3, palette.hull_dark, palette.turret,
                );
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -7.0, -7.2, 13.0, 14.4, turret_lift, palette.hull_top.opacity(0.36));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, ink(0.96));
                // Commander & gunner hatches + Berezhok panoramic sight
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -3.5, 4.4, turret_lift, 3.6, palette.hull_dark, ink(0.94));
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -3.5, -4.4, turret_lift, 3.6, palette.hull_dark, ink(0.94));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 3.5, -5.5, 4.6, 4.2, turret_lift - 0.8, hex_hsla(0x161f2b, 0.96));
                // ICONIC twin red-tipped Kornet ATGM launcher pods on BOTH sides!
                draw_kornet_pods(self, window, tank, tc, ts, turret_lift);
            }

            // =================================================================
            // RU 5: T-72B3M — Angular cheek Kontakt-5/Relikt ERA wedges + Sosna-U
            // =================================================================
            TankModelId::RuT72B3M => {
                // Rear stowage bustle rack
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -23.5, -11.0, 5.2, 22.0, turret_lift + 0.8, hex_hsla(0x1a222b, 0.94));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -23.5, -11.0, 5.2, 22.0, turret_lift + 0.8, 1.25, ink(0.95));
                // Core turret wrapped in angular Kontakt-5 arrowhead cheek wedges
                let t_poly: [(f32, f32); 8] = [
                    (22.5, -5.8), (22.5, 5.8), (11.5, 18.6), (-12.5, 17.0),
                    (-19.0, 11.5), (-19.0, -11.5), (-12.5, -17.0), (11.5, -18.6),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &t_poly, turret_lift, 2.7, palette.hull_dark, palette.turret,
                );
                // Prominent angular cheek ERA wedge panels
                let left_era: [(f32, f32); 4] = [(21.5, -5.8), (11.0, -17.6), (2.0, -15.5), (14.5, -5.2)];
                let right_era: [(f32, f32); 4] = [(21.5, 5.8), (11.0, 17.6), (2.0, 15.5), (14.5, 5.2)];
                fill_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &left_era, turret_lift - 0.4, palette.hull_top.opacity(0.62));
                fill_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &right_era, turret_lift - 0.4, palette.hull_top.opacity(0.62));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &left_era, turret_lift - 0.4, 1.25, ink(0.94));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &right_era, turret_lift - 0.4, 1.25, ink(0.94));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.7, ink(0.96));
                // Sosna-U thermal sight box (left-front) + commander cupola & MG (right)
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.5, -10.0, 5.8, 4.6, turret_lift - 0.6, hex_hsla(0x141b24, 0.96));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.5, -10.0, 5.8, 4.6, turret_lift - 0.6, 1.0, ink(0.94));
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -4.0, 6.4, turret_lift - 0.4, 5.0, palette.hull_dark, ink(0.95));
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -4.0, -6.4, turret_lift, 4.6, palette.hull_dark, ink(0.95));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 0.5, 5.8, 10.5, 1.8, turret_lift - 0.6, hex_hsla(0x161c24, 1.0));
                draw_smoke_dischargers(self, window, tank, tc, ts, -5.5, 16.8, turret_lift);
            }

            // =================================================================
            // RU 6: T-80U — Angled cheek ERA + hanging rubber flaps + 3-tone camo
            // =================================================================
            TankModelId::RuT80U => {
                // Rear snorkel/stowage box
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -23.0, -10.5, 4.8, 21.0, turret_lift + 0.8, hex_hsla(0x1a222b, 0.94));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -23.0, -10.5, 4.8, 21.0, turret_lift + 0.8, 1.25, ink(0.95));
                let t_poly: [(f32, f32); 8] = [
                    (22.2, -6.0), (22.2, 6.0), (11.5, 18.4), (-11.5, 16.8),
                    (-18.8, 11.2), (-18.8, -11.2), (-11.5, -16.8), (11.5, -18.4),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &t_poly, turret_lift, 2.7, palette.hull_dark, palette.turret,
                );
                // 3-tone olive + ochre/tan + dark charcoal camo on turret roof
                if realistic_paint {
                    fill_poly_rot(
                        self, window, tank.x, tank.y, tank.turret_angle,
                        &[(12.0, -15.0), (20.0, -6.0), (8.0, 5.0), (-4.0, -12.0)],
                        turret_lift, hex_hsla(0xb08f55, 0.80),
                    );
                    fill_poly_rot(
                        self, window, tank.x, tank.y, tank.turret_angle,
                        &[(-14.0, 2.0), (4.0, 3.0), (2.0, 15.5), (-15.0, 11.0)],
                        turret_lift, hex_hsla(0x1c211b, 0.72),
                    );
                }
                // Angled Kontakt-5 cheek ERA wedges
                let left_era: [(f32, f32); 4] = [(21.2, -6.0), (11.2, -17.4), (3.0, -15.2), (14.5, -5.2)];
                let right_era: [(f32, f32); 4] = [(21.2, 6.0), (11.2, 17.4), (3.0, 15.2), (14.5, 5.2)];
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &left_era, turret_lift - 0.3, 1.2, ink(0.92));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &right_era, turret_lift - 0.3, 1.2, ink(0.92));
                // Signature T-80U hanging black rubber screen flaps draped along cheek front edges!
                let left_flap: [(f32, f32); 4] = [(22.8, -6.4), (12.8, -18.8), (10.8, -17.8), (20.8, -5.6)];
                let right_flap: [(f32, f32); 4] = [(22.8, 6.4), (12.8, 18.8), (10.8, 17.8), (20.8, 5.6)];
                fill_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &left_flap, turret_lift + 1.2, hex_hsla(0x14191f, 0.96));
                fill_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &right_flap, turret_lift + 1.2, hex_hsla(0x14191f, 0.96));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.7, ink(0.96));
                // Commander cupola (right) + MG + gunner hatch (left)
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -3.5, 6.4, turret_lift - 0.4, 5.0, palette.hull_dark, ink(0.95));
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -3.5, -6.4, turret_lift, 4.6, palette.hull_dark, ink(0.95));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 1.0, 5.8, 10.5, 1.8, turret_lift - 0.6, hex_hsla(0x161c24, 1.0));
                draw_smoke_dischargers(self, window, tank, tc, ts, -5.0, 16.6, turret_lift);
            }

            // =================================================================
            // RU 7: BTR-90 — Berezhok turret + twin red-tipped Kornet ATGM pods
            // =================================================================
            TankModelId::RuBtr90 => {
                let t_poly: [(f32, f32); 8] = [
                    (12.2, -5.0), (12.2, 5.0), (6.2, 11.2), (-8.2, 11.2),
                    (-12.8, 7.4), (-12.8, -7.4), (-8.2, -11.2), (6.2, -11.2),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &t_poly, turret_lift - 0.4, 2.4, palette.hull_dark, palette.turret,
                );
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -6.8, -7.0, 12.5, 14.0, turret_lift - 0.4, palette.hull_top.opacity(0.36));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift - 0.4, 1.6, ink(0.96));
                // Twin hatches + panoramic sight + roof AGS-30 grenade launcher
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -3.5, 4.2, turret_lift - 0.4, 3.5, palette.hull_dark, ink(0.94));
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -3.5, -4.2, turret_lift - 0.4, 3.5, palette.hull_dark, ink(0.94));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 3.2, -5.4, 4.4, 4.0, turret_lift - 1.0, hex_hsla(0x161f2b, 0.96));
                // Twin red-tipped Kornet ATGM launcher pods on both sides!
                draw_kornet_pods(self, window, tank, tc, ts, turret_lift - 0.4);
            }

            // =================================================================
            // RU 8: T-90M Proryv — Angular welded turret + rear bustle + UDP RCWS
            // =================================================================
            TankModelId::RuT90MProryv => {
                // Iconic large rear external armored ammo bustle box (Proryv signature!)
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -29.5, -12.8, 11.2, 25.6, turret_lift + 2.2, palette.hull_dark);
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -29.5, -12.8, 11.2, 25.6, turret_lift, palette.turret);
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -28.0, -10.8, 8.2, 21.6, turret_lift, palette.hull_top.opacity(0.38));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -29.5, -12.8, 11.2, 25.6, turret_lift, 1.55, ink(0.96));

                // Angular welded Proryv turret wrapped in heavy Relikt cheek wedges!
                let t_poly: [(f32, f32); 8] = [
                    (24.2, -6.2), (24.2, 6.2), (11.8, 19.2), (-14.0, 17.6),
                    (-19.2, 13.5), (-19.2, -13.5), (-14.0, -17.6), (11.8, -19.2),
                ];
                draw_extruded_base(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &t_poly, turret_lift, 2.8, palette.hull_dark, palette.turret,
                );
                // Massive Relikt cheek ERA wedge blocks
                let left_relikt: [(f32, f32); 4] = [(23.0, -6.0), (11.4, -18.2), (2.2, -16.0), (15.5, -5.2)];
                let right_relikt: [(f32, f32); 4] = [(23.0, 6.0), (11.4, 18.2), (2.2, 16.0), (15.5, 5.2)];
                fill_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &left_relikt, turret_lift - 0.5, palette.hull_top.opacity(0.65));
                fill_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &right_relikt, turret_lift - 0.5, palette.hull_top.opacity(0.65));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &left_relikt, turret_lift - 0.5, 1.3, ink(0.95));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &right_relikt, turret_lift - 0.5, 1.3, ink(0.95));
                stroke_poly_rot(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.7, ink(0.96));

                // Roof Relikt ERA tiles + Sosna-U gunner sight + Kalina PK PAN commander sight
                let mut roof_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut roof_pb, tank.x, tank.y, tc, ts, 2.0, -11.5, 6.0, 6.5, turret_lift - 0.4);
                self.push_rot_rect_to_builder(&mut roof_pb, tank.x, tank.y, tc, ts, 2.0, 5.0, 6.0, 6.5, turret_lift - 0.4);
                if let Ok(path) = roof_pb.build() {
                    window.paint_path(path, palette.hull_top.opacity(0.55));
                }
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 8.5, -10.2, 5.5, 4.6, turret_lift - 0.6, hex_hsla(0x141b24, 0.96));
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -11.5, -7.2, turret_lift - 1.0, 3.6, hex_hsla(0x161f2b, 0.96), palette.accent.opacity(0.85));
                draw_hatch(self, window, tank.x, tank.y, tank.turret_angle, -4.5, -6.5, turret_lift, 4.6, palette.hull_dark, ink(0.95));
                // UDP T05BV-1 RCWS remote weapon station on right roof!
                draw_rcws_pod(self, window, tank, -4.5, 6.8, turret_lift, palette.accent);
                draw_smoke_dischargers(self, window, tank, tc, ts, -6.5, 17.4, turret_lift);
            }

            _ => {}
        }
    }
}
