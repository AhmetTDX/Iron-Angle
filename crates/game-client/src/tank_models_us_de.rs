use game_core::protocol::{TankModelId, TankSnapshot};
use gpui::{px, Hsla, PathBuilder, Pixels, Point, Window};

use super::{fill_screen_circle_quad, hex_hsla, stroke_screen_circle_quad, Canvas25D, TankPalette};

const INK_HEX: u32 = 0x0d1217;

#[inline]
fn ink(alpha: f32) -> Hsla {
    hex_hsla(INK_HEX, alpha)
}

#[allow(clippy::too_many_arguments)]
fn fill_rot_poly_us_de(
    canvas: &Canvas25D,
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
        pts.push(canvas.w2s_rot(cx, cy, angle, lx, ly, y_lift));
    }
    canvas.fill_poly(window, &pts, color);
}

#[allow(clippy::too_many_arguments)]
fn stroke_rot_poly_us_de(
    canvas: &Canvas25D,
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
        pts.push(canvas.w2s_rot(cx, cy, angle, lx, ly, y_lift));
    }
    canvas.stroke_poly(window, &pts, width, color);
}

/// Draws a 2.5D extruded polygon: shadow/bevel wall at `y_lift + extrude_dy`,
/// main top surface at `y_lift`, and crisp inked outline.
#[allow(clippy::too_many_arguments)]
fn draw_extruded_poly(
    canvas: &Canvas25D,
    window: &mut Window,
    cx: f32,
    cy: f32,
    angle: f32,
    local_pts: &[(f32, f32)],
    y_lift: f32,
    extrude_dy: f32,
    side_color: Hsla,
    top_color: Hsla,
    outline_w: f32,
) {
    fill_rot_poly_us_de(canvas, window, cx, cy, angle, local_pts, y_lift + extrude_dy, side_color);
    stroke_rot_poly_us_de(canvas, window, cx, cy, angle, local_pts, y_lift + extrude_dy, 1.3, ink(0.92));
    fill_rot_poly_us_de(canvas, window, cx, cy, angle, local_pts, y_lift, top_color);
    stroke_rot_poly_us_de(canvas, window, cx, cy, angle, local_pts, y_lift, outline_w, ink(0.96));
}

/// Paints Bundeswehr Flecktarn / NATO 3-tone camo blotches on a hull deck.
#[allow(clippy::too_many_arguments)]
fn paint_flecktarn_hull(
    canvas: &Canvas25D,
    window: &mut Window,
    tank: &TankSnapshot,
    vhx: f32,
    vhy: f32,
    hull_lift: f32,
) {
    let sx = vhx / 32.0;
    let sy = vhy / 22.0;
    let brown = hex_hsla(0x4c3c28, 0.76);
    let dark = hex_hsla(0x181f1a, 0.74);
    let deep_green = hex_hsla(0x283827, 0.68);

    let p1 = [
        (5.0 * sx, -15.0 * sy),
        (23.0 * sx, -13.0 * sy),
        (19.0 * sx, -1.0 * sy),
        (3.0 * sx, -4.0 * sy),
    ];
    let p2 = [
        (-26.0 * sx, 2.0 * sy),
        (-9.0 * sx, 1.0 * sy),
        (-7.0 * sx, 15.0 * sy),
        (-27.0 * sx, 13.5 * sy),
    ];
    let p3 = [
        (-13.0 * sx, -15.0 * sy),
        (4.0 * sx, -14.0 * sy),
        (0.0 * sx, 5.0 * sy),
        (-16.0 * sx, 1.0 * sy),
    ];
    let p4 = [
        (13.0 * sx, 4.0 * sy),
        (28.0 * sx, 5.0 * sy),
        (24.0 * sx, 15.0 * sy),
        (10.0 * sx, 14.0 * sy),
    ];
    let p5 = [
        (-26.0 * sx, -13.0 * sy),
        (-15.0 * sx, -14.0 * sy),
        (-14.0 * sx, -4.0 * sy),
        (-25.0 * sx, -5.0 * sy),
    ];

    fill_rot_poly_us_de(canvas, window, tank.x, tank.y, tank.hull_angle, &p1, hull_lift, brown);
    fill_rot_poly_us_de(canvas, window, tank.x, tank.y, tank.hull_angle, &p2, hull_lift, brown);
    fill_rot_poly_us_de(canvas, window, tank.x, tank.y, tank.hull_angle, &p3, hull_lift, dark);
    fill_rot_poly_us_de(canvas, window, tank.x, tank.y, tank.hull_angle, &p4, hull_lift, dark);
    fill_rot_poly_us_de(canvas, window, tank.x, tank.y, tank.hull_angle, &p5, hull_lift, deep_green);
}

/// Paints Flecktarn camo blotches on a turret roof.
fn paint_flecktarn_turret(
    canvas: &Canvas25D,
    window: &mut Window,
    tank: &TankSnapshot,
    turret_lift: f32,
) {
    let brown = hex_hsla(0x4c3c28, 0.72);
    let dark = hex_hsla(0x181f1a, 0.70);
    fill_rot_poly_us_de(
        canvas,
        window,
        tank.x,
        tank.y,
        tank.turret_angle,
        &[(2.0, -12.0), (14.0, -9.0), (10.0, 2.0), (-2.0, -1.0)],
        turret_lift,
        brown,
    );
    fill_rot_poly_us_de(
        canvas,
        window,
        tank.x,
        tank.y,
        tank.turret_angle,
        &[(-16.0, 2.0), (-3.0, 1.0), (-1.0, 12.0), (-15.0, 11.0)],
        turret_lift,
        dark,
    );
}

/// Draws a crisp inked remote weapon station (CROWS / FLW-200) on a turret roof.
#[allow(clippy::too_many_arguments)]
fn draw_rcws_unit(
    canvas: &Canvas25D,
    window: &mut Window,
    tank: &TankSnapshot,
    rx: f32,
    ry: f32,
    turret_lift: f32,
) {
    let lift = turret_lift - 1.8;
    // Base pedestal
    canvas.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, rx - 3.6, ry - 3.2, 7.2, 6.4, lift + 1.1, hex_hsla(0x171e26, 0.96));
    canvas.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, rx - 3.4, ry - 3.0, 6.8, 6.0, lift, hex_hsla(0x28323f, 0.98));
    canvas.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, rx - 3.4, ry - 3.0, 6.8, 6.0, lift, 1.3, ink(0.95));
    // Optic sensor window
    canvas.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, rx + 1.2, ry - 2.3, 1.8, 2.0, lift, hex_hsla(0x38bdf8, 0.88));
    // RCWS heavy MG barrel
    canvas.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, rx + 2.8, ry - 0.8, 10.5, 1.9, lift, hex_hsla(0x131820, 1.0));
    canvas.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, rx + 2.8, ry - 0.8, 10.5, 1.9, lift, 0.9, ink(0.95));
}

/// Draws a pair of cheek smoke grenade launcher banks on a turret.
#[allow(clippy::too_many_arguments)]
fn draw_smoke_banks(
    canvas: &Canvas25D,
    window: &mut Window,
    tank: &TankSnapshot,
    tc: f32,
    ts: f32,
    sx: f32,
    sy: f32,
    turret_lift: f32,
) {
    let mut pb = PathBuilder::fill();
    canvas.push_rot_rect_to_builder(&mut pb, tank.x, tank.y, tc, ts, sx, -sy - 2.6, 5.2, 2.6, turret_lift);
    canvas.push_rot_rect_to_builder(&mut pb, tank.x, tank.y, tc, ts, sx, sy, 5.2, 2.6, turret_lift);
    if let Ok(path) = pb.build() {
        window.paint_path(path, hex_hsla(0x1b222c, 0.96));
    }
    canvas.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, sx, -sy - 2.6, 5.2, 2.6, turret_lift, 1.1, ink(0.92));
    canvas.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, sx, sy, 5.2, 2.6, turret_lift, 1.1, ink(0.92));
}

/// Draws a Leopard 2 style rear MTU diesel engine deck with dual circular radiator grilles + louvers.
#[allow(clippy::too_many_arguments)]
fn draw_leopard2_engine_deck(
    canvas: &Canvas25D,
    window: &mut Window,
    tank: &TankSnapshot,
    vhx: f32,
    hc: f32,
    hs: f32,
    hull_lift: f32,
) {
    // Rear engine deck plate recess
    canvas.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 3.0, -14.8, 21.5, 29.6, hull_lift, hex_hsla(0x141a21, 0.45));
    canvas.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 3.0, -14.8, 21.5, 29.6, hull_lift, 1.2, ink(0.82));

    // Twin iconic circular radiator fan grilles
    let fan_l = canvas.w2s_rot(tank.x, tank.y, tank.hull_angle, -vhx + 17.0, -7.8, hull_lift);
    let fan_r = canvas.w2s_rot(tank.x, tank.y, tank.hull_angle, -vhx + 17.0, 7.8, hull_lift);
    for fan in [fan_l, fan_r] {
        fill_screen_circle_quad(window, fan.x.into(), fan.y.into(), 5.0 * canvas.zoom, hex_hsla(0x11171f, 0.92));
        stroke_screen_circle_quad(window, fan.x.into(), fan.y.into(), 5.0 * canvas.zoom, (1.2 * canvas.zoom).max(0.9), ink(0.92));
        stroke_screen_circle_quad(window, fan.x.into(), fan.y.into(), 2.6 * canvas.zoom, (0.9 * canvas.zoom).max(0.7), hex_hsla(0x475569, 0.72));
    }

    // Rear slatted exhaust louvers
    let mut louv_pb = PathBuilder::fill();
    for &dx in &[-vhx + 4.5, -vhx + 8.5] {
        canvas.push_rot_rect_to_builder(&mut louv_pb, tank.x, tank.y, hc, hs, dx, -13.2, 2.8, 11.4, hull_lift);
        canvas.push_rot_rect_to_builder(&mut louv_pb, tank.x, tank.y, hc, hs, dx, 1.8, 2.8, 11.4, hull_lift);
    }
    if let Ok(path) = louv_pb.build() {
        window.paint_path(path, hex_hsla(0x0f151c, 0.92));
    }
}

/// Draws a wide Abrams AGT1500 gas-turbine rear engine deck with twin big grille boxes.
#[allow(clippy::too_many_arguments)]
fn draw_abrams_engine_deck(
    canvas: &Canvas25D,
    window: &mut Window,
    tank: &TankSnapshot,
    vhx: f32,
    hc: f32,
    hs: f32,
    hull_lift: f32,
) {
    let mut grille_pb = PathBuilder::fill();
    for &dx in &[-vhx + 3.5, -vhx + 11.8] {
        canvas.push_rot_rect_to_builder(&mut grille_pb, tank.x, tank.y, hc, hs, dx, -15.0, 6.8, 13.0, hull_lift);
        canvas.push_rot_rect_to_builder(&mut grille_pb, tank.x, tank.y, hc, hs, dx, 2.0, 6.8, 13.0, hull_lift);
    }
    if let Ok(path) = grille_pb.build() {
        window.paint_path(path, hex_hsla(0x131920, 0.90));
    }
    // Crisp louver slats across turbine intakes
    let mut slat = PathBuilder::stroke(px((1.0 * canvas.zoom).max(0.8)));
    for &dx in &[-vhx + 5.6, -vhx + 8.2, -vhx + 13.9, -vhx + 16.5] {
        slat.move_to(canvas.w2s_rot(tank.x, tank.y, tank.hull_angle, dx, -14.5, hull_lift));
        slat.line_to(canvas.w2s_rot(tank.x, tank.y, tank.hull_angle, dx, -2.5, hull_lift));
        slat.move_to(canvas.w2s_rot(tank.x, tank.y, tank.hull_angle, dx, 2.5, hull_lift));
        slat.line_to(canvas.w2s_rot(tank.x, tank.y, tank.hull_angle, dx, 14.5, hull_lift));
    }
    if let Ok(path) = slat.build() {
        window.paint_path(path, hex_hsla(0x64748b, 0.42));
    }
    // Rear turbine exhaust louver bar
    canvas.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 0.6, -10.5, 2.4, 21.0, hull_lift + 0.8, hex_hsla(0x0f141a, 0.95));
}

/// Draws vertical seam dividers along both ballistic side skirts.
#[allow(clippy::too_many_arguments)]
fn draw_skirt_seams(
    canvas: &Canvas25D,
    window: &mut Window,
    tank: &TankSnapshot,
    vhx: f32,
    vhy: f32,
    skirt_w: f32,
    panels: usize,
    y_lift: f32,
) {
    let mut seam = PathBuilder::stroke(px((1.15 * canvas.zoom).max(0.85)));
    let span = vhx * 2.0 - 2.4;
    for i in 1..panels {
        let sx = -vhx + 1.2 + span * (i as f32 / panels as f32);
        seam.move_to(canvas.w2s_rot(tank.x, tank.y, tank.hull_angle, sx, -vhy - 0.8, y_lift));
        seam.line_to(canvas.w2s_rot(tank.x, tank.y, tank.hull_angle, sx, -vhy - 0.8 + skirt_w, y_lift));
        seam.move_to(canvas.w2s_rot(tank.x, tank.y, tank.hull_angle, sx, vhy + 0.8 - skirt_w, y_lift));
        seam.line_to(canvas.w2s_rot(tank.x, tank.y, tank.hull_angle, sx, vhy + 0.8, y_lift));
    }
    if let Ok(path) = seam.build() {
        window.paint_path(path, ink(0.86));
    }
}

impl Canvas25D {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_hull_us_de(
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
        let model = tank.tank_model;
        let bevel_lift = hull_lift + 2.5;

        match model {
            // =================================================================
            // US 1: M48A5 PATTON — US Olive Drab cast boat-oval hull, fenders
            // =================================================================
            TankModelId::UsM48A5Patton => {
                // Exposed outer track fenders with stowage boxes
                let mut fender_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut fender_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, -vhy + 0.8, vhx * 1.62, 5.2, hull_lift + 1.5);
                self.push_rot_rect_to_builder(&mut fender_pb, tank.x, tank.y, hc, hs, -vhx + 2.0, vhy - 6.0, vhx * 1.62, 5.2, hull_lift + 1.5);
                if let Ok(path) = fender_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 2.0, -vhy + 0.8, vhx * 1.62, 5.2, hull_lift + 1.5, 1.3, ink(0.90));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 2.0, vhy - 6.0, vhx * 1.62, 5.2, hull_lift + 1.5, 1.3, ink(0.90));

                // Cast boat-shaped oval bow hull (extruded 2.5D bevel + main deck)
                let hull_poly: [(f32, f32); 10] = [
                    (vhx + 1.2, -7.2),
                    (vhx + 1.2, 7.2),
                    (vhx - 5.5, vhy - 6.8),
                    (vhx - 14.0, vhy - 5.2),
                    (-vhx + 3.0, vhy - 5.2),
                    (-vhx + 1.0, vhy - 8.4),
                    (-vhx + 1.0, -vhy + 8.4),
                    (-vhx + 3.0, -vhy + 5.2),
                    (vhx - 14.0, -vhy + 5.2),
                    (vhx - 5.5, -vhy + 6.8),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 2.5, palette.hull_dark, palette.hull_main, 1.6);

                // Cast rounded glacis top-edge bevel highlight
                fill_rot_poly_us_de(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &[(vhx - 0.8, -6.5), (vhx - 0.8, 6.5), (vhx - 13.5, 12.2), (vhx - 13.5, -12.2)],
                    hull_lift, palette.hull_top.opacity(0.48),
                );
                // Central circular driver hatch + periscope rim
                let drv = self.w2s_rot(tank.x, tank.y, tank.hull_angle, vhx - 14.5, 0.0, hull_lift);
                fill_screen_circle_quad(window, drv.x.into(), drv.y.into(), 3.8 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, drv.x.into(), drv.y.into(), 3.8 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.94));

                // 6-panel twin rear engine deck louvers
                let mut deck_pb = PathBuilder::fill();
                for &dx in &[-vhx + 4.5, -vhx + 11.2, -vhx + 17.9] {
                    self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, dx, -13.0, 5.2, 11.0, hull_lift);
                    self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, dx, 2.0, 5.2, 11.0, hull_lift);
                }
                if let Ok(path) = deck_pb.build() {
                    window.paint_path(path, hex_hsla(0x131920, 0.88));
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.0, -13.5, 19.6, 27.0, hull_lift, 1.1, ink(0.75));
            }

            // =================================================================
            // US 2: M60A3 TTS — Straight sloped glacis, fender boxes, twin deck
            // =================================================================
            TankModelId::UsM60A3Tts => {
                // Side fenders with stowage bins
                let mut fender_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut fender_pb, tank.x, tank.y, hc, hs, -vhx + 1.8, -vhy + 0.6, vhx * 1.76, 5.4, hull_lift + 1.5);
                self.push_rot_rect_to_builder(&mut fender_pb, tank.x, tank.y, hc, hs, -vhx + 1.8, vhy - 6.0, vhx * 1.76, 5.4, hull_lift + 1.5);
                if let Ok(path) = fender_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.8, -vhy + 0.6, vhx * 1.76, 5.4, hull_lift + 1.5, 1.3, ink(0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.8, vhy - 6.0, vhx * 1.76, 5.4, hull_lift + 1.5, 1.3, ink(0.92));

                // Straight-edged M60 sloped hull
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 0.8, -vhy + 6.8),
                    (vhx + 0.8, vhy - 6.8),
                    (vhx - 6.0, vhy - 5.0),
                    (-vhx + 2.5, vhy - 5.0),
                    (-vhx + 1.0, vhy - 7.8),
                    (-vhx + 1.0, -vhy + 7.8),
                    (-vhx + 2.5, -vhy + 5.0),
                    (vhx - 6.0, -vhy + 5.0),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 2.5, palette.hull_dark, palette.hull_main, 1.6);

                // Flat sloped front glacis highlight + seam
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 13.5, -vhy + 7.2, 12.6, vhy * 2.0 - 14.4, hull_lift, palette.hull_top.opacity(0.48));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 13.5, -vhy + 7.2, 12.6, vhy * 2.0 - 14.4, hull_lift, 1.0, ink(0.68));
                // Central driver hatch + 3 periscopes
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.5, -3.6, 5.8, 7.2, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.5, -3.6, 5.8, 7.2, hull_lift, 1.1, ink(0.92));

                // 6-panel rear engine louvers
                let mut deck_pb = PathBuilder::fill();
                for &dx in &[-vhx + 4.5, -vhx + 11.4, -vhx + 18.3] {
                    self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, dx, -13.2, 5.4, 11.2, hull_lift);
                    self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, dx, 2.0, 5.4, 11.2, hull_lift);
                }
                if let Ok(path) = deck_pb.build() {
                    window.paint_path(path, hex_hsla(0x131920, 0.90));
                }
            }

            // =================================================================
            // US 3: M60A1 AOS — Classic US Olive Drab M60 hull + air cleaners
            // =================================================================
            TankModelId::UsM60A1Aos => {
                // Side fenders + prominent rear fender air-cleaner boxes
                let mut fender_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut fender_pb, tank.x, tank.y, hc, hs, -vhx + 1.8, -vhy + 0.6, vhx * 1.74, 5.4, hull_lift + 1.5);
                self.push_rot_rect_to_builder(&mut fender_pb, tank.x, tank.y, hc, hs, -vhx + 1.8, vhy - 6.0, vhx * 1.74, 5.4, hull_lift + 1.5);
                if let Ok(path) = fender_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.8, -vhy + 0.6, vhx * 1.74, 5.4, hull_lift + 1.5, 1.3, ink(0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.8, vhy - 6.0, vhx * 1.74, 5.4, hull_lift + 1.5, 1.3, ink(0.92));

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 0.8, -vhy + 7.0),
                    (vhx + 0.8, vhy - 7.0),
                    (vhx - 6.2, vhy - 5.0),
                    (-vhx + 2.4, vhy - 5.0),
                    (-vhx + 1.0, vhy - 7.8),
                    (-vhx + 1.0, -vhy + 7.8),
                    (-vhx + 2.4, -vhy + 5.0),
                    (vhx - 6.2, -vhy + 5.0),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 2.5, palette.hull_dark, palette.hull_main, 1.6);

                // Glacis bevel highlight
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 13.0, -vhy + 7.4, 12.2, vhy * 2.0 - 14.8, hull_lift, palette.hull_top.opacity(0.46));
                // Rear fender twin air cleaner boxes
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.0, -vhy + 1.2, 11.0, 4.2, hull_lift + 0.4, palette.hull_top.opacity(0.55));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.0, -vhy + 1.2, 11.0, 4.2, hull_lift + 0.4, 1.1, ink(0.90));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.0, vhy - 5.4, 11.0, 4.2, hull_lift + 0.4, palette.hull_top.opacity(0.55));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.0, vhy - 5.4, 11.0, 4.2, hull_lift + 0.4, 1.1, ink(0.90));

                // Central driver hatch
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.2, -3.5, 5.6, 7.0, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.2, -3.5, 5.6, 7.0, hull_lift, 1.1, ink(0.92));

                // Rear engine louvers
                let mut deck_pb = PathBuilder::fill();
                for &dx in &[-vhx + 4.5, -vhx + 11.4, -vhx + 18.3] {
                    self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, dx, -13.0, 5.4, 11.0, hull_lift);
                    self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, dx, 2.0, 5.4, 11.0, hull_lift);
                }
                if let Ok(path) = deck_pb.build() {
                    window.paint_path(path, hex_hsla(0x131920, 0.88));
                }
            }

            // =================================================================
            // US 4: M3A3 BRADLEY — Desert Tan boxy tracked IFV + spaced armor
            // =================================================================
            TankModelId::UsM3a3Bradley => {
                // Bolted spaced-armor side skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 0.8, vhx * 2.0 - 2.0, 4.8, hull_lift + 1.4);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 4.0, vhx * 2.0 - 2.0, 4.8, hull_lift + 1.4);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, -vhy - 0.8, vhx * 2.0 - 2.0, 4.8, hull_lift + 1.4, 1.3, ink(0.94));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, vhy - 4.0, vhx * 2.0 - 2.0, 4.8, hull_lift + 1.4, 1.3, ink(0.94));
                draw_skirt_seams(self, window, tank, vhx, vhy, 4.8, 5, hull_lift + 1.4);

                // Boxy tall Bradley IFV hull (extruded 2.5D wall + deck)
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 0.5, -vhy + 4.4),
                    (vhx + 0.5, vhy - 4.4),
                    (vhx - 5.5, vhy - 2.6),
                    (-vhx + 1.2, vhy - 2.6),
                    (-vhx + 0.6, vhy - 4.5),
                    (-vhx + 0.6, -vhy + 4.5),
                    (-vhx + 1.2, -vhy + 2.6),
                    (vhx - 5.5, -vhy + 2.6),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 2.7, palette.hull_dark, palette.hull_main, 1.6);

                // Sloped front glacis highlight
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.5, -vhy + 4.8, 13.8, vhy * 2.0 - 9.6, hull_lift, palette.hull_top.opacity(0.48));
                // Left-front driver hatch + periscopes
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 13.0, -vhy + 6.0, 6.2, 6.2, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 13.0, -vhy + 6.0, 6.2, 6.2, hull_lift, 1.2, ink(0.94));
                // Right-front engine deck louver grille (classic Bradley layout!)
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 13.5, 1.8, 10.5, vhy - 7.5, hull_lift, hex_hsla(0x141a21, 0.90));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 13.5, 1.8, 10.5, vhy - 7.5, hull_lift, 1.1, ink(0.92));

                // Rear troop roof hatch + rear cargo ramp seams
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, -vhy + 5.8, 11.5, vhy * 2.0 - 11.6, hull_lift, palette.hull_top.opacity(0.36));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, -vhy + 5.8, 11.5, vhy * 2.0 - 11.6, hull_lift, 1.2, ink(0.84));
            }

            // =================================================================
            // US 5: M1A1 SA — Desert Tan wide Abrams hull + 7-panel skirts
            // =================================================================
            TankModelId::UsM1A1Sa => {
                // Wide 7-panel heavy ballistic side skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 1.0, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 4.4, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, -vhy - 1.0, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0, 1.3, ink(0.94));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, vhy - 4.4, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0, 1.3, ink(0.94));
                draw_skirt_seams(self, window, tank, vhx, vhy, 5.4, 7, hull_lift + 1.0);

                // Wide angular Abrams upper hull
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.6, -vhy + 5.0),
                    (vhx + 1.6, vhy - 5.0),
                    (vhx - 4.5, vhy - 3.6),
                    (-vhx + 1.5, vhy - 3.6),
                    (-vhx + 0.5, vhy - 5.8),
                    (-vhx + 0.5, -vhy + 5.8),
                    (-vhx + 1.5, -vhy + 3.6),
                    (vhx - 4.5, -vhy + 3.6),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 2.5, palette.hull_dark, palette.hull_main, 1.6);

                // Steep flat Abrams glacis highlight + central driver hatch
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.5, -vhy + 5.6, 14.8, vhy * 2.0 - 11.2, hull_lift, palette.hull_top.opacity(0.45));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.8, -4.0, 6.2, 8.0, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.8, -4.0, 6.2, 8.0, hull_lift, 1.2, ink(0.92));

                draw_abrams_engine_deck(self, window, tank, vhx, hc, hs, hull_lift);
            }

            // =================================================================
            // US 6: M1A1 ABRAMS — Desert Tan classic Abrams + twin turbine deck
            // =================================================================
            TankModelId::UsM1A1Abrams => {
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 1.0, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 4.4, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, -vhy - 1.0, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0, 1.3, ink(0.94));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, vhy - 4.4, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0, 1.3, ink(0.94));
                draw_skirt_seams(self, window, tank, vhx, vhy, 5.4, 7, hull_lift + 1.0);

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.6, -vhy + 5.0),
                    (vhx + 1.6, vhy - 5.0),
                    (vhx - 4.5, vhy - 3.6),
                    (-vhx + 1.5, vhy - 3.6),
                    (-vhx + 0.5, vhy - 5.8),
                    (-vhx + 0.5, -vhy + 5.8),
                    (-vhx + 1.5, -vhy + 3.6),
                    (vhx - 4.5, -vhy + 3.6),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 2.5, palette.hull_dark, palette.hull_main, 1.6);

                // Glacis bevel highlight + forward mudguard corner tabs + central driver hatch
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.5, -vhy + 5.6, 14.8, vhy * 2.0 - 11.2, hull_lift, palette.hull_top.opacity(0.48));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.8, -4.0, 6.2, 8.0, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.8, -4.0, 6.2, 8.0, hull_lift, 1.2, ink(0.92));

                // Twin fuel-cap hatches flanking rear deck
                let cap_l = self.w2s_rot(tank.x, tank.y, tank.hull_angle, -vhx + 21.5, -vhy + 7.2, hull_lift);
                let cap_r = self.w2s_rot(tank.x, tank.y, tank.hull_angle, -vhx + 21.5, vhy - 7.2, hull_lift);
                for c in [cap_l, cap_r] {
                    fill_screen_circle_quad(window, c.x.into(), c.y.into(), 2.2 * self.zoom, palette.hull_dark);
                    stroke_screen_circle_quad(window, c.x.into(), c.y.into(), 2.2 * self.zoom, (1.0 * self.zoom).max(0.8), ink(0.9));
                }

                draw_abrams_engine_deck(self, window, tank, vhx, hc, hs, hull_lift);
            }

            // =================================================================
            // US 7: STRYKER M1134 — US Forest Olive 8x8 flat-sloped wheeled hull
            // =================================================================
            TankModelId::UsStrykerM1134 => {
                // Sharp angular 8x8 Stryker hull (tires drawn by wheeled chassis layer)
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 2.2, -vhy + 5.6),
                    (vhx + 2.2, vhy - 5.6),
                    (vhx - 6.8, vhy - 1.6),
                    (-vhx + 1.8, vhy - 1.6),
                    (-vhx + 0.5, vhy - 4.2),
                    (-vhx + 0.5, -vhy + 4.2),
                    (-vhx + 1.8, -vhy + 1.6),
                    (vhx - 6.8, -vhy + 1.6),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 2.4, palette.hull_dark, palette.hull_main, 1.6);

                // Flat-sloped glacis highlight
                fill_rot_poly_us_de(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &[(vhx + 1.0, -vhy + 6.0), (vhx + 1.0, vhy - 6.0), (vhx - 13.0, vhy - 3.0), (vhx - 13.0, -vhy + 3.0)],
                    hull_lift, palette.hull_top.opacity(0.45),
                );
                // Left-front driver hatch + periscope block
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.5, -vhy + 4.6, 6.8, 6.2, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.5, -vhy + 4.6, 6.8, 6.2, hull_lift, 1.2, ink(0.94));
                // Right-front engine louver grille
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 17.5, 2.0, 12.2, vhy - 5.8, hull_lift, hex_hsla(0x131920, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 17.5, 2.0, 12.2, vhy - 5.8, hull_lift, 1.2, ink(0.92));
                let mut louv = PathBuilder::stroke(px((1.0 * self.zoom).max(0.8)));
                for &lx in &[vhx - 15.0, vhx - 12.2, vhx - 9.4, vhx - 6.8] {
                    louv.move_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, lx, 2.8, hull_lift));
                    louv.line_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, lx, vhy - 4.4, hull_lift));
                }
                if let Ok(path) = louv.build() {
                    window.paint_path(path, hex_hsla(0x94a3b8, 0.36));
                }

                // Side applique / slat rail bars along upper flanks
                let mut rail_pb = PathBuilder::stroke(px((1.6 * self.zoom).max(1.0)));
                rail_pb.move_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, -vhx + 3.0, -vhy + 1.8, hull_lift));
                rail_pb.line_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, vhx - 7.0, -vhy + 1.8, hull_lift));
                rail_pb.move_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, -vhx + 3.0, vhy - 1.8, hull_lift));
                rail_pb.line_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, vhx - 7.0, vhy - 1.8, hull_lift));
                if let Ok(path) = rail_pb.build() {
                    window.paint_path(path, ink(0.85));
                }

                // Rear squad hatches + rear stowage rack
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 6.0, -10.0, 13.0, 20.0, hull_lift, palette.hull_top.opacity(0.32));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 6.0, -10.0, 13.0, 20.0, hull_lift, 1.1, ink(0.82));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 2.0, -10.5, 3.4, 21.0, hull_lift + 0.4, hex_hsla(0x1b232e, 0.94));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 2.0, -10.5, 3.4, 21.0, hull_lift + 0.4, 1.1, ink(0.92));
            }

            // =================================================================
            // US 8: M1A2 SEPv3 — Desert Tan heavy Abrams + TUSK/ARAT ERA skirts
            // =================================================================
            TankModelId::UsM1A2Sepv3 => {
                // Heavy 7-panel side skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 1.0, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 4.4, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, -vhy - 1.0, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0, 1.3, ink(0.94));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, vhy - 4.4, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0, 1.3, ink(0.94));
                draw_skirt_seams(self, window, tank, vhx, vhy, 5.4, 7, hull_lift + 1.0);

                // Heavy ARAT / TUSK reactive armor tiles along outer flanks
                let mut era_pb = PathBuilder::fill();
                for i in 0..6 {
                    let ex = -vhx + 10.5 + i as f32 * 8.4;
                    self.push_rot_rect_to_builder(&mut era_pb, tank.x, tank.y, hc, hs, ex, -vhy - 2.3, 6.8, 2.6, hull_lift + 0.5);
                    self.push_rot_rect_to_builder(&mut era_pb, tank.x, tank.y, hc, hs, ex, vhy - 0.3, 6.8, 2.6, hull_lift + 0.5);
                }
                if let Ok(path) = era_pb.build() {
                    window.paint_path(path, palette.hull_top);
                }
                for i in 0..6 {
                    let ex = -vhx + 10.5 + i as f32 * 8.4;
                    self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, ex, -vhy - 2.3, 6.8, 2.6, hull_lift + 0.5, 1.1, ink(0.92));
                    self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, ex, vhy - 0.3, 6.8, 2.6, hull_lift + 0.5, 1.1, ink(0.92));
                }

                // Wide heavy Abrams upper hull
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.8, -vhy + 5.0),
                    (vhx + 1.8, vhy - 5.0),
                    (vhx - 4.5, vhy - 3.6),
                    (-vhx + 1.5, vhy - 3.6),
                    (-vhx + 0.5, vhy - 5.8),
                    (-vhx + 0.5, -vhy + 5.8),
                    (-vhx + 1.5, -vhy + 3.6),
                    (vhx - 4.5, -vhy + 3.6),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 2.5, palette.hull_dark, palette.hull_main, 1.7);

                // Upgraded heavy front glacis pack + central driver hatch
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.2, -vhy + 5.6, 14.8, vhy * 2.0 - 11.2, hull_lift, palette.hull_top.opacity(0.54));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.2, -vhy + 5.6, 14.8, vhy * 2.0 - 11.2, hull_lift, 1.1, ink(0.76));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.0, -4.2, 6.4, 8.4, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.0, -4.2, 6.4, 8.4, hull_lift, 1.2, ink(0.94));

                draw_abrams_engine_deck(self, window, tank, vhx, hc, hs, hull_lift);
            }

            // =================================================================
            // DE 1: LEOPARD 1A1 — Bundeswehr olive + Flecktarn sleek hull
            // =================================================================
            TankModelId::DeLeopard1A1 => {
                // Sleek side mudguard skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.5, -vhy - 0.4, vhx * 2.0 - 3.0, 4.4, hull_lift + 1.3);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.5, vhy - 4.0, vhx * 2.0 - 3.0, 4.4, hull_lift + 1.3);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.5, -vhy - 0.4, vhx * 2.0 - 3.0, 4.4, hull_lift + 1.3, 1.2, ink(0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.5, vhy - 4.0, vhx * 2.0 - 3.0, 4.4, hull_lift + 1.3, 1.2, ink(0.92));

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.5, -vhy + 5.2),
                    (vhx + 1.5, vhy - 5.2),
                    (vhx - 6.0, vhy - 3.6),
                    (-vhx + 2.0, vhy - 3.6),
                    (-vhx + 0.8, vhy - 6.0),
                    (-vhx + 0.8, -vhy + 6.0),
                    (-vhx + 2.0, -vhy + 3.6),
                    (vhx - 6.0, -vhy + 3.6),
                ];
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, bevel_lift, palette.hull_dark);
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, bevel_lift, 1.3, ink(0.92));
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, palette.hull_main);
                if realistic_paint {
                    paint_flecktarn_hull(self, window, tank, vhx, vhy, hull_lift);
                }
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.6, ink(0.96));

                // Sharp sloped glacis bevel + right-front driver hatch
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.0, -vhy + 5.4, 13.8, vhy * 2.0 - 10.8, hull_lift, palette.hull_top.opacity(0.42));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.0, 4.0, 5.8, 5.8, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.0, 4.0, 5.8, 5.8, hull_lift, 1.1, ink(0.92));

                // Long Leopard 1 rear MTU engine deck grilles
                let mut deck_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, -vhx + 4.5, -12.8, 17.0, 10.6, hull_lift);
                self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, -vhx + 4.5, 2.2, 17.0, 10.6, hull_lift);
                if let Ok(path) = deck_pb.build() {
                    window.paint_path(path, hex_hsla(0x121820, 0.88));
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, -12.8, 17.0, 10.6, hull_lift, 1.0, ink(0.84));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 4.5, 2.2, 17.0, 10.6, hull_lift, 1.0, ink(0.84));
            }

            // =================================================================
            // DE 2: LEOPARD 1A5 — Flecktarn camo + rubber skirts + spare tracks
            // =================================================================
            TankModelId::DeLeopard1A5 => {
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.2, -vhy - 0.6, vhx * 2.0 - 2.4, 4.8, hull_lift + 1.2);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.2, vhy - 4.2, vhx * 2.0 - 2.4, 4.8, hull_lift + 1.2);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.2, -vhy - 0.6, vhx * 2.0 - 2.4, 4.8, hull_lift + 1.2, 1.3, ink(0.94));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.2, vhy - 4.2, vhx * 2.0 - 2.4, 4.8, hull_lift + 1.2, 1.3, ink(0.94));
                draw_skirt_seams(self, window, tank, vhx, vhy, 4.8, 6, hull_lift + 1.2);

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.5, -vhy + 5.2),
                    (vhx + 1.5, vhy - 5.2),
                    (vhx - 6.0, vhy - 3.6),
                    (-vhx + 2.0, vhy - 3.6),
                    (-vhx + 0.8, vhy - 6.0),
                    (-vhx + 0.8, -vhy + 6.0),
                    (-vhx + 2.0, -vhy + 3.6),
                    (vhx - 6.0, -vhy + 3.6),
                ];
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, bevel_lift, palette.hull_dark);
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, bevel_lift, 1.3, ink(0.92));
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, palette.hull_main);
                if realistic_paint {
                    paint_flecktarn_hull(self, window, tank, vhx, vhy, hull_lift);
                }
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.6, ink(0.96));

                // Glacis highlight + spare track rack across nose
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.0, -vhy + 5.4, 13.8, vhy * 2.0 - 10.8, hull_lift, palette.hull_top.opacity(0.40));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 5.5, -8.5, 3.2, 17.0, hull_lift, hex_hsla(0x1c232d, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 5.5, -8.5, 3.2, 17.0, hull_lift, 1.0, ink(0.92));
                // Right-front driver hatch
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.0, 4.0, 5.8, 5.8, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.0, 4.0, 5.8, 5.8, hull_lift, 1.1, ink(0.92));

                // Rear MTU engine grilles
                let mut deck_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, -vhx + 4.5, -12.8, 17.0, 10.6, hull_lift);
                self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, -vhx + 4.5, 2.2, 17.0, 10.6, hull_lift);
                if let Ok(path) = deck_pb.build() {
                    window.paint_path(path, hex_hsla(0x121820, 0.88));
                }
            }

            // =================================================================
            // DE 3: LEOPARD 1A3 — Flecktarn camo + welded-turret Leopard 1 hull
            // =================================================================
            TankModelId::DeLeopard1A3 => {
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.4, -vhy - 0.5, vhx * 2.0 - 2.8, 4.6, hull_lift + 1.2);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.4, vhy - 4.1, vhx * 2.0 - 2.8, 4.6, hull_lift + 1.2);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.4, -vhy - 0.5, vhx * 2.0 - 2.8, 4.6, hull_lift + 1.2, 1.3, ink(0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.4, vhy - 4.1, vhx * 2.0 - 2.8, 4.6, hull_lift + 1.2, 1.3, ink(0.92));
                draw_skirt_seams(self, window, tank, vhx, vhy, 4.6, 6, hull_lift + 1.2);

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.5, -vhy + 5.2),
                    (vhx + 1.5, vhy - 5.2),
                    (vhx - 6.0, vhy - 3.6),
                    (-vhx + 2.0, vhy - 3.6),
                    (-vhx + 0.8, vhy - 6.0),
                    (-vhx + 0.8, -vhy + 6.0),
                    (-vhx + 2.0, -vhy + 3.6),
                    (vhx - 6.0, -vhy + 3.6),
                ];
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, bevel_lift, palette.hull_dark);
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, bevel_lift, 1.3, ink(0.92));
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, palette.hull_main);
                if realistic_paint {
                    paint_flecktarn_hull(self, window, tank, vhx, vhy, hull_lift);
                }
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.6, ink(0.96));

                // Glacis bevel highlight + right driver hatch
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.0, -vhy + 5.4, 13.8, vhy * 2.0 - 10.8, hull_lift, palette.hull_top.opacity(0.42));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.0, 4.0, 5.8, 5.8, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.0, 4.0, 5.8, 5.8, hull_lift, 1.1, ink(0.92));

                // Rear engine grilles
                let mut deck_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, -vhx + 4.5, -12.8, 17.0, 10.6, hull_lift);
                self.push_rot_rect_to_builder(&mut deck_pb, tank.x, tank.y, hc, hs, -vhx + 4.5, 2.2, 17.0, 10.6, hull_lift);
                if let Ok(path) = deck_pb.build() {
                    window.paint_path(path, hex_hsla(0x121820, 0.88));
                }
            }

            // =================================================================
            // DE 4: MARDER 1A3 — Long sloped IFV hull + rear troop hatches
            // =================================================================
            TankModelId::DeMarder1a3 => {
                // Bolted 1A3 spaced side skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 0.6, vhx * 2.0 - 2.0, 4.4, hull_lift + 1.3);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 3.8, vhx * 2.0 - 2.0, 4.4, hull_lift + 1.3);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, -vhy - 0.6, vhx * 2.0 - 2.0, 4.4, hull_lift + 1.3, 1.2, ink(0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, vhy - 3.8, vhx * 2.0 - 2.0, 4.4, hull_lift + 1.3, 1.2, ink(0.92));
                draw_skirt_seams(self, window, tank, vhx, vhy, 4.4, 5, hull_lift + 1.3);

                // Long sharply-sloped Marder IFV hull
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 2.5, -vhy + 5.8),
                    (vhx + 2.5, vhy - 5.8),
                    (vhx - 8.5, vhy - 2.4),
                    (-vhx + 1.2, vhy - 2.4),
                    (-vhx + 0.5, vhy - 4.4),
                    (-vhx + 0.5, -vhy + 4.4),
                    (-vhx + 1.2, -vhy + 2.4),
                    (vhx - 8.5, -vhy + 2.4),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 2.5, palette.hull_dark, palette.hull_main, 1.6);

                // Long needle-sloped front glacis highlight
                fill_rot_poly_us_de(
                    self, window, tank.x, tank.y, tank.hull_angle,
                    &[(vhx + 1.2, -vhy + 6.0), (vhx + 1.2, vhy - 6.0), (vhx - 15.0, vhy - 3.4), (vhx - 15.0, -vhy + 3.4)],
                    hull_lift, palette.hull_top.opacity(0.46),
                );
                // Left-front driver hatch + right-front engine louver grille
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.5, -vhy + 5.0, 6.2, 5.8, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.5, -vhy + 5.0, 6.2, 5.8, hull_lift, 1.1, ink(0.92));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.5, 1.8, 11.2, vhy - 6.2, hull_lift, hex_hsla(0x131920, 0.90));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 15.5, 1.8, 11.2, vhy - 6.2, hull_lift, 1.1, ink(0.92));

                // Iconic 4 rear troop roof hatches
                for &hx_off in &[-vhx + 4.5, -vhx + 11.5] {
                    for &hy_off in &[-8.2, 1.4] {
                        self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, hx_off, hy_off, 5.5, 6.8, hull_lift, palette.hull_dark);
                        self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, hx_off, hy_off, 5.5, 6.8, hull_lift, 1.1, ink(0.92));
                    }
                }
            }

            // =================================================================
            // DE 5: LEOPARD 2A5 — Dark slate-charcoal NATO grey-green hull
            // =================================================================
            TankModelId::DeLeopard2A5 => {
                // Heavy front ballistic side skirts + rear skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 1.0, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 4.4, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, -vhy - 1.0, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0, 1.3, ink(0.94));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, vhy - 4.4, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0, 1.3, ink(0.94));
                draw_skirt_seams(self, window, tank, vhx, vhy, 5.4, 7, hull_lift + 1.0);

                // Long sleek Leopard 2 upper hull
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.8, -vhy + 5.2),
                    (vhx + 1.8, vhy - 5.2),
                    (vhx - 5.5, vhy - 3.6),
                    (-vhx + 1.5, vhy - 3.6),
                    (-vhx + 0.5, vhy - 6.0),
                    (-vhx + 0.5, -vhy + 6.0),
                    (-vhx + 1.5, -vhy + 3.6),
                    (vhx - 5.5, -vhy + 3.6),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 2.5, palette.hull_dark, palette.hull_main, 1.6);

                // Clean sloped front glacis top-edge bevel highlight + right driver hatch
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.8, -vhy + 5.6, 15.0, vhy * 2.0 - 11.2, hull_lift, palette.hull_top.opacity(0.46));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.2, 4.5, 6.2, 6.2, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.2, 4.5, 6.2, 6.2, hull_lift, 1.2, ink(0.94));

                draw_leopard2_engine_deck(self, window, tank, vhx, hc, hs, hull_lift);
            }

            // =================================================================
            // DE 6: LEOPARD 2A4 — Bundeswehr olive + Flecktarn + boxy 2A4 hull
            // =================================================================
            TankModelId::DeLeopard2A4 => {
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, -vhy - 1.0, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 1.0, vhy - 4.4, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, -vhy - 1.0, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0, 1.3, ink(0.94));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.0, vhy - 4.4, vhx * 2.0 - 1.5, 5.4, hull_lift + 1.0, 1.3, ink(0.94));
                draw_skirt_seams(self, window, tank, vhx, vhy, 5.4, 7, hull_lift + 1.0);

                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 1.5, -vhy + 5.2),
                    (vhx + 1.5, vhy - 5.2),
                    (vhx - 5.5, vhy - 3.6),
                    (-vhx + 1.5, vhy - 3.6),
                    (-vhx + 0.5, vhy - 6.0),
                    (-vhx + 0.5, -vhy + 6.0),
                    (-vhx + 1.5, -vhy + 3.6),
                    (vhx - 5.5, -vhy + 3.6),
                ];
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, bevel_lift, palette.hull_dark);
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, bevel_lift, 1.3, ink(0.92));
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, palette.hull_main);
                if realistic_paint {
                    paint_flecktarn_hull(self, window, tank, vhx, vhy, hull_lift);
                }
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 1.6, ink(0.96));

                // Glacis highlight + spare track links + right-front driver hatch
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.5, -vhy + 5.6, 14.5, vhy * 2.0 - 11.2, hull_lift, palette.hull_top.opacity(0.40));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 5.2, -9.0, 3.0, 18.0, hull_lift, hex_hsla(0x1c232d, 0.90));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 5.2, -9.0, 3.0, 18.0, hull_lift, 1.0, ink(0.90));
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.0, 4.5, 6.2, 6.2, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.0, 4.5, 6.2, 6.2, hull_lift, 1.2, ink(0.94));

                draw_leopard2_engine_deck(self, window, tank, vhx, hc, hs, hull_lift);
            }

            // =================================================================
            // DE 7: WIESEL 1A2 TOW — Tiny ultra-compact cute tracked carrier!
            // =================================================================
            TankModelId::DeWiesel1a2Tow => {
                // All dimensions scaled strictly to compact (vhx, vhy)!
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 0.8, -vhy + 3.8),
                    (vhx + 0.8, vhy - 3.8),
                    (vhx - 4.2, vhy - 1.6),
                    (-vhx + 1.0, vhy - 1.6),
                    (-vhx + 0.4, vhy - 3.4),
                    (-vhx + 0.4, -vhy + 3.4),
                    (-vhx + 1.0, -vhy + 1.6),
                    (vhx - 4.2, -vhy + 1.6),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 2.2, palette.hull_dark, palette.hull_main, 1.6);

                // Sloped front hood highlight
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 9.0, -vhy + 3.6, 8.6, vhy * 2.0 - 7.2, hull_lift, palette.hull_top.opacity(0.46));
                // Left-front engine louver vent (Wiesel signature!)
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 8.2, -vhy + 3.8, 6.4, vhy - 4.6, hull_lift, hex_hsla(0x131920, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 8.2, -vhy + 3.8, 6.4, vhy - 4.6, hull_lift, 1.0, ink(0.92));
                // Right-front compact driver hatch
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 8.6, 1.0, 4.4, 4.4, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 8.6, 1.0, 4.4, 4.4, hull_lift, 1.0, ink(0.94));
                // Compact rear ammo/stowage deck hatch
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 2.4, -vhy + 3.8, 6.0, vhy * 2.0 - 7.6, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 2.4, -vhy + 3.8, 6.0, vhy * 2.0 - 7.6, hull_lift, 1.1, ink(0.92));
            }

            // =================================================================
            // DE 8: LEOPARD 2A7+ — Modern Bundeswehr olive + heavy modular skirts
            // =================================================================
            TankModelId::DeLeopard2A7Plus => {
                // Extra-heavy modular urban-warfare side skirts
                let mut skirt_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 0.8, -vhy - 1.6, vhx * 2.0 - 1.2, 6.2, hull_lift + 0.9);
                self.push_rot_rect_to_builder(&mut skirt_pb, tank.x, tank.y, hc, hs, -vhx + 0.8, vhy - 4.6, vhx * 2.0 - 1.2, 6.2, hull_lift + 0.9);
                if let Ok(path) = skirt_pb.build() {
                    window.paint_path(path, palette.hull_dark);
                }
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 0.8, -vhy - 1.6, vhx * 2.0 - 1.2, 6.2, hull_lift + 0.9, 1.4, ink(0.95));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 0.8, vhy - 4.6, vhx * 2.0 - 1.2, 6.2, hull_lift + 0.9, 1.4, ink(0.95));
                draw_skirt_seams(self, window, tank, vhx, vhy, 6.2, 7, hull_lift + 0.9);

                // Heavy modern Leopard 2A7+ upper hull
                let hull_poly: [(f32, f32); 8] = [
                    (vhx + 2.0, -vhy + 5.0),
                    (vhx + 2.0, vhy - 5.0),
                    (vhx - 5.2, vhy - 3.4),
                    (-vhx + 1.5, vhy - 3.4),
                    (-vhx + 0.5, vhy - 5.8),
                    (-vhx + 0.5, -vhy + 5.8),
                    (-vhx + 1.5, -vhy + 3.4),
                    (vhx - 5.2, -vhy + 3.4),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.hull_angle, &hull_poly, hull_lift, 2.6, palette.hull_dark, palette.hull_main, 1.7);

                // Reinforced front bow composite armor pack + bevel highlight
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.5, -vhy + 5.2, 15.0, vhy * 2.0 - 10.4, hull_lift, palette.hull_top.opacity(0.55));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 14.5, -vhy + 5.2, 15.0, vhy * 2.0 - 10.4, hull_lift, 1.1, ink(0.78));
                // Right-front driver hatch
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.2, 4.5, 6.2, 6.2, hull_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, vhx - 16.2, 4.5, 6.2, 6.2, hull_lift, 1.2, ink(0.94));

                draw_leopard2_engine_deck(self, window, tank, vhx, hc, hs, hull_lift);

                // Rear-right modern APU / AC cooling unit box
                self.fill_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.2, vhy - 9.2, 6.8, 5.2, hull_lift - 0.6, palette.hull_top.opacity(0.65));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx + 1.2, vhy - 9.2, 6.8, 5.2, hull_lift - 0.6, 1.1, ink(0.94));
            }

            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_turret_us_de(
        &self,
        window: &mut Window,
        tank: &TankSnapshot,
        palette: &TankPalette,
        realistic_paint: bool,
        tc: f32,
        ts: f32,
        turret_lift: f32,
    ) {
        let model = tank.tank_model;

        match model {
            // =================================================================
            // US 1: M48A5 PATTON — Round cast dome turret + M19 cupola
            // =================================================================
            TankModelId::UsM48A5Patton => {
                // Rear wire bustle basket
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -23.8, -9.5, 5.6, 19.0, turret_lift + 0.6, hex_hsla(0x192028, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -23.8, -9.5, 5.6, 19.0, turret_lift + 0.6, 1.3, ink(0.95));

                let t_poly: [(f32, f32); 10] = [
                    (17.5, -7.2), (17.5, 7.2), (11.2, 14.5), (1.0, 16.6), (-10.0, 14.5),
                    (-18.5, 8.8), (-18.5, -8.8), (-10.0, -14.5), (1.0, -16.6), (11.2, -14.5),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 2.3, palette.hull_dark, palette.turret, 1.6);

                // Cast dome roof highlight
                fill_rot_poly_us_de(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &[(11.5, -5.8), (11.5, 5.8), (2.0, 11.2), (-9.0, 9.2), (-9.0, -9.2), (2.0, -11.2)],
                    turret_lift, palette.hull_top.opacity(0.36),
                );
                // M19 Commander cupola (right) + pintle .50 cal MG + loader hatch (left)
                let cup = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -2.5, 5.8, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, -6.0, turret_lift);
                fill_screen_circle_quad(window, cup.x.into(), cup.y.into(), 6.8 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cup.x.into(), cup.y.into(), 6.8 * self.zoom, (1.4 * self.zoom).max(1.0), ink(0.95));
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.5 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.5 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.92));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 2.2, 4.8, 10.5, 1.8, turret_lift - 0.5, hex_hsla(0x11171e, 1.0));
            }

            // =================================================================
            // US 2: M60A3 TTS — Elongated M60 turret + thermal shroud + cupola
            // =================================================================
            TankModelId::UsM60A3Tts => {
                // Rear bustle basket
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -26.2, -10.2, 6.5, 20.4, turret_lift + 0.5, hex_hsla(0x192028, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -26.2, -10.2, 6.5, 20.4, turret_lift + 0.5, 1.3, ink(0.95));

                let t_poly: [(f32, f32); 12] = [
                    (20.8, -6.2), (20.8, 6.2), (15.0, 13.8), (6.0, 17.0), (-4.0, 16.0), (-14.8, 12.2),
                    (-20.2, 8.8), (-20.2, -8.8), (-14.8, -12.2), (-4.0, -16.0), (6.0, -17.0), (15.0, -13.8),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 2.4, palette.hull_dark, palette.turret, 1.6);

                // Top bevel highlight
                fill_rot_poly_us_de(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &[(14.5, -5.0), (14.5, 5.0), (4.0, 11.5), (-12.0, 8.5), (-12.0, -8.5), (4.0, -11.5)],
                    turret_lift, palette.hull_top.opacity(0.36),
                );
                // TTS Thermal shroud / searchlight box over mantlet
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 13.0, -4.6, 6.4, 5.4, turret_lift - 0.6, hex_hsla(0x1e2835, 0.98));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 13.0, -4.6, 6.4, 5.4, turret_lift - 0.6, 1.2, ink(0.95));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 18.4, -3.6, 1.4, 3.4, turret_lift - 0.6, hex_hsla(0x38bdf8, 0.86));
                // Right-side TTS thermal sight blister
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 5.5, 9.2, 5.8, 4.4, turret_lift - 0.5, hex_hsla(0x1b242f, 0.96));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 5.5, 9.2, 5.8, 4.4, turret_lift - 0.5, 1.1, ink(0.94));
                // Smoke launchers
                draw_smoke_banks(self, window, tank, tc, ts, 4.0, 14.2, turret_lift);

                // M19 cupola + loader hatch
                let cup = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 5.6, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.5, -6.2, turret_lift);
                fill_screen_circle_quad(window, cup.x.into(), cup.y.into(), 6.8 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cup.x.into(), cup.y.into(), 6.8 * self.zoom, (1.4 * self.zoom).max(1.0), ink(0.95));
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.5 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.5 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.92));
            }

            // =================================================================
            // US 3: M60A1 AOS — Classic needle-nose M60A1 turret + rear basket
            // =================================================================
            TankModelId::UsM60A1Aos => {
                // Classic wire rear basket
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -26.5, -9.8, 6.5, 19.6, turret_lift + 0.5, hex_hsla(0x192028, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -26.5, -9.8, 6.5, 19.6, turret_lift + 0.5, 1.3, ink(0.95));

                // Sharper needle-nose M60A1 cast turret
                let t_poly: [(f32, f32); 12] = [
                    (22.2, -5.0), (22.2, 5.0), (15.5, 12.8), (6.5, 16.4), (-3.5, 15.8), (-14.5, 12.0),
                    (-20.2, 8.4), (-20.2, -8.4), (-14.5, -12.0), (-3.5, -15.8), (6.5, -16.4), (15.5, -12.8),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 2.4, palette.hull_dark, palette.turret, 1.6);

                // Needle-nose roof bevel
                fill_rot_poly_us_de(
                    self, window, tank.x, tank.y, tank.turret_angle,
                    &[(17.0, -4.0), (17.0, 4.0), (5.0, 10.8), (-12.5, 8.0), (-12.5, -8.0), (5.0, -10.8)],
                    turret_lift, palette.hull_top.opacity(0.38),
                );
                // Twin optical rangefinder blisters on flanks
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 2.0, -16.2, 4.5, 3.0, turret_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 2.0, -16.2, 4.5, 3.0, turret_lift, 1.0, ink(0.92));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 2.0, 13.2, 4.5, 3.0, turret_lift, palette.hull_dark);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 2.0, 13.2, 4.5, 3.0, turret_lift, 1.0, ink(0.92));

                // M19 cupola + pintle MG + loader hatch
                let cup = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.2, 5.5, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.2, -6.0, turret_lift);
                fill_screen_circle_quad(window, cup.x.into(), cup.y.into(), 7.0 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cup.x.into(), cup.y.into(), 7.0 * self.zoom, (1.4 * self.zoom).max(1.0), ink(0.95));
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.5 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.5 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.92));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 2.5, 4.5, 9.5, 1.7, turret_lift - 0.5, hex_hsla(0x11171e, 1.0));
            }

            // =================================================================
            // US 4: M3A3 BRADLEY — Bushmaster turret + RIGHT-SIDE twin TOW box!
            // =================================================================
            TankModelId::UsM3a3Bradley => {
                // Compact angular 2-man Bradley Bushmaster turret
                let t_poly: [(f32, f32); 8] = [
                    (13.8, -6.2), (13.8, 6.2), (6.5, 11.8), (-11.5, 11.4),
                    (-14.2, 8.2), (-14.2, -8.2), (-11.5, -11.4), (6.5, -11.8),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 2.4, palette.hull_dark, palette.turret, 1.6);

                // Top roof bevel plate
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -9.5, -8.0, 17.0, 16.0, turret_lift, palette.hull_top.opacity(0.38));

                // Signature RIGHT-SIDE armored twin TOW-2 launcher box!
                let tow_lift = turret_lift - 1.2;
                // Extruded box shadow
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -8.5, 10.6, 17.5, 6.8, tow_lift + 1.8, palette.hull_dark);
                // Main armored TOW box
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -8.5, 10.6, 17.5, 6.8, tow_lift, palette.turret);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -8.5, 10.6, 17.5, 6.8, tow_lift, 1.5, ink(0.96));
                // Twin TOW launch tube divider & dark front caps
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.2, 11.3, 2.2, 2.3, tow_lift, hex_hsla(0x0f151c, 0.96));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.2, 14.3, 2.2, 2.3, tow_lift, hex_hsla(0x0f151c, 0.96));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -8.0, 13.7, 15.0, 0.9, tow_lift, ink(0.80));

                // CIV panoramic commander thermal sight + hatches
                let civ = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -6.0, 5.2, turret_lift - 0.8);
                fill_screen_circle_quad(window, civ.x.into(), civ.y.into(), 3.2 * self.zoom, hex_hsla(0x161f29, 0.96));
                stroke_screen_circle_quad(window, civ.x.into(), civ.y.into(), 3.2 * self.zoom, (1.1 * self.zoom).max(0.8), hex_hsla(0x38bdf8, 0.85));
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.5, -5.2, turret_lift);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 3.8 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 3.8 * self.zoom, (1.1 * self.zoom).max(0.8), ink(0.92));

                // Front cheek smoke dischargers
                draw_smoke_banks(self, window, tank, tc, ts, 7.5, 8.2, turret_lift);
            }

            // =================================================================
            // US 5: M1A1 SA — Long angular Abrams turret + blow-off + bustle
            // =================================================================
            TankModelId::UsM1A1Sa => {
                // Deep rear bustle stowage rack
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -30.8, -14.5, 6.6, 29.0, turret_lift + 0.5, hex_hsla(0x192028, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -30.8, -14.5, 6.6, 29.0, turret_lift + 0.5, 1.4, ink(0.96));

                // Wide angular Abrams turret
                let t_poly: [(f32, f32); 8] = [
                    (22.5, -7.8), (22.5, 7.8), (11.5, 19.0), (-23.5, 17.6),
                    (-24.5, 14.8), (-24.5, -14.8), (-23.5, -17.6), (11.5, -19.0),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 2.5, palette.hull_dark, palette.turret, 1.6);

                // Cheek armor bevel highlights
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &[(21.2, -7.4), (11.2, -17.8), (4.5, -15.5), (15.2, -6.5)], turret_lift, palette.hull_top.opacity(0.52));
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &[(21.2, 7.4), (11.2, 17.8), (4.5, 15.5), (15.2, 6.5)], turret_lift, palette.hull_top.opacity(0.52));

                // Signature Abrams twin rear blow-off panels
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -22.5, -14.2, 12.2, 12.4, turret_lift, palette.hull_top.opacity(0.42));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -22.5, -14.2, 12.2, 12.4, turret_lift, 1.2, ink(0.86));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -22.5, 1.8, 12.2, 12.4, turret_lift, palette.hull_top.opacity(0.42));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -22.5, 1.8, 12.2, 12.4, turret_lift, 1.2, ink(0.86));

                // GPS gunner's primary sight doghouse (right-front)
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 8.2, 6.2, 6.8, 5.2, turret_lift - 0.5, hex_hsla(0x141b23, 0.96));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 8.2, 6.2, 6.8, 5.2, turret_lift - 0.5, 1.1, ink(0.95));
                // Commander cupola + loader hatch + CROWS-style MG
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -2.5, 7.5, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, -7.8, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 5.0 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.94));
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.5 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.5 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.92));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 2.2, 6.5, 10.0, 1.8, turret_lift - 0.6, hex_hsla(0x11171e, 1.0));
                draw_smoke_banks(self, window, tank, tc, ts, 5.0, 16.5, turret_lift);
            }

            // =================================================================
            // US 6: M1A1 ABRAMS — Classic Desert Tan angular wedge turret
            // =================================================================
            TankModelId::UsM1A1Abrams => {
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -30.5, -14.2, 6.4, 28.4, turret_lift + 0.5, hex_hsla(0x192028, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -30.5, -14.2, 6.4, 28.4, turret_lift + 0.5, 1.4, ink(0.96));

                let t_poly: [(f32, f32); 8] = [
                    (22.2, -7.6), (22.2, 7.6), (11.2, 18.8), (-23.2, 17.5),
                    (-24.2, 14.6), (-24.2, -14.6), (-23.2, -17.5), (11.2, -18.8),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 2.5, palette.hull_dark, palette.turret, 1.6);

                // Cheek bevels
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &[(21.0, -7.2), (11.0, -17.6), (4.5, -15.4), (15.0, -6.2)], turret_lift, palette.hull_top.opacity(0.50));
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &[(21.0, 7.2), (11.0, 17.6), (4.5, 15.4), (15.0, 6.2)], turret_lift, palette.hull_top.opacity(0.50));

                // Twin blow-off panels
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -22.2, -14.0, 12.0, 12.2, turret_lift, palette.hull_top.opacity(0.42));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -22.2, -14.0, 12.0, 12.2, turret_lift, 1.2, ink(0.86));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -22.2, 1.8, 12.0, 12.2, turret_lift, palette.hull_top.opacity(0.42));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -22.2, 1.8, 12.0, 12.2, turret_lift, 1.2, ink(0.86));

                // GPS sight box + twin hatches
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 8.2, 6.0, 6.6, 5.2, turret_lift - 0.5, hex_hsla(0x141b23, 0.96));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 8.2, 6.0, 6.6, 5.2, turret_lift - 0.5, 1.1, ink(0.94));
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -2.5, 7.2, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, -7.5, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 4.8 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 4.8 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.94));
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.4 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.4 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.92));
                draw_smoke_banks(self, window, tank, tc, ts, 5.0, 16.4, turret_lift);
            }

            // =================================================================
            // US 7: STRYKER M1134 — Tall elevated twin-tube TOW-2 hammerhead!
            // =================================================================
            TankModelId::UsStrykerM1134 => {
                // Roof turntable ring & armored pedestal base
                let ring = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -1.0, 0.0, turret_lift + 1.0);
                fill_screen_circle_quad(window, ring.x.into(), ring.y.into(), 9.2 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ring.x.into(), ring.y.into(), 9.2 * self.zoom, (1.5 * self.zoom).max(1.0), ink(0.95));

                // Tall vertical elevation mast column
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -4.5, -3.6, 7.2, 7.2, turret_lift - 1.5, hex_hsla(0x1f2833, 0.98));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -4.5, -3.6, 7.2, 7.2, turret_lift - 1.5, 1.3, ink(0.96));

                // Elevated T-shaped armored TOW-2 HAMMERHEAD launcher pod!
                let head_lift = turret_lift - 4.4;
                // Hammerhead cross-arm & central FLIR sight housing
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -5.0, -13.5, 11.5, 27.0, head_lift + 1.8, palette.hull_dark);
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -5.0, -13.5, 11.5, 27.0, head_lift, palette.turret);
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -5.0, -13.5, 11.5, 27.0, head_lift, 1.5, ink(0.96));

                // Twin prominent TOW-2 launch tubes (left & right of hammerhead)
                for &ty in &[-13.0, 6.2] {
                    self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -9.5, ty, 20.5, 6.8, head_lift - 0.5, palette.hull_top.opacity(0.88));
                    self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -9.5, ty, 20.5, 6.8, head_lift - 0.5, 1.5, ink(0.96));
                    // Dark front missile muzzle cap + rear exhaust cone
                    self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 9.2, ty + 1.0, 2.2, 4.8, head_lift - 0.5, hex_hsla(0x0d1217, 0.98));
                    self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -11.0, ty + 1.4, 2.0, 4.0, head_lift - 0.5, hex_hsla(0x1f2937, 0.95));
                }
                // Central armored FLIR/TAS optical sight window
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -3.2, -4.4, 9.2, 8.8, head_lift - 0.6, hex_hsla(0x18212b, 0.98));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -3.2, -4.4, 9.2, 8.8, head_lift - 0.6, 1.2, ink(0.96));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 4.2, -2.6, 1.8, 5.2, head_lift - 0.6, hex_hsla(0x38bdf8, 0.92));
            }

            // =================================================================
            // US 8: M1A2 SEPv3 — Extra cheek armor + CITV + CROWS RCWS!
            // =================================================================
            TankModelId::UsM1A2Sepv3 => {
                // Extended heavy rear bustle rack
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -31.8, -15.2, 7.2, 30.4, turret_lift + 0.5, hex_hsla(0x192028, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -31.8, -15.2, 7.2, 30.4, turret_lift + 0.5, 1.4, ink(0.96));

                // Heavy SEPv3 turret with thickened front cheeks
                let t_poly: [(f32, f32); 8] = [
                    (24.0, -8.2), (24.0, 8.2), (12.2, 20.0), (-23.8, 18.4),
                    (-25.0, 15.2), (-25.0, -15.2), (-23.8, -18.4), (12.2, -20.0),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 2.7, palette.hull_dark, palette.turret, 1.7);

                // Heavy NGAP cheek armor applique wedge bevels
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &[(22.8, -7.8), (11.8, -19.0), (4.0, -16.2), (15.5, -6.5)], turret_lift, palette.hull_top.opacity(0.60));
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &[(22.8, -7.8), (11.8, -19.0), (4.0, -16.2), (15.5, -6.5)], turret_lift, 1.1, ink(0.80));
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &[(22.8, 7.8), (11.8, 19.0), (4.0, 16.2), (15.5, 6.5)], turret_lift, palette.hull_top.opacity(0.60));
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &[(22.8, 7.8), (11.8, 19.0), (4.0, 16.2), (15.5, 6.5)], turret_lift, 1.1, ink(0.80));

                // Twin rear blow-off panels
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -23.0, -14.6, 12.5, 12.8, turret_lift, palette.hull_top.opacity(0.42));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -23.0, -14.6, 12.5, 12.8, turret_lift, 1.2, ink(0.88));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -23.0, 1.8, 12.5, 12.8, turret_lift, palette.hull_top.opacity(0.42));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -23.0, 1.8, 12.5, 12.8, turret_lift, 1.2, ink(0.88));

                // GPS gunner's sight doghouse (right-front)
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 8.8, 6.4, 6.8, 5.4, turret_lift - 0.5, hex_hsla(0x141b23, 0.96));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 8.8, 6.4, 6.8, 5.4, turret_lift - 0.5, 1.1, ink(0.95));
                // CITV panoramic independent thermal sight (left-front)
                let citv = self.w2s_rot(tank.x, tank.y, tank.turret_angle, 8.0, -8.5, turret_lift - 0.8);
                fill_screen_circle_quad(window, citv.x.into(), citv.y.into(), 3.8 * self.zoom, hex_hsla(0x121922, 0.98));
                stroke_screen_circle_quad(window, citv.x.into(), citv.y.into(), 3.8 * self.zoom, (1.2 * self.zoom).max(0.9), hex_hsla(0x38bdf8, 0.90));

                // CROWS-LP remote weapon station (RCWS) on commander side!
                draw_rcws_unit(self, window, tank, -2.8, 7.6, turret_lift);
                // Loader hatch
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.8, -8.0, turret_lift);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.6 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.6 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.94));
                draw_smoke_banks(self, window, tank, tc, ts, 5.5, 17.5, turret_lift);
            }

            // =================================================================
            // DE 1: LEOPARD 1A1 — Rounded cast turret + Flecktarn + rear basket
            // =================================================================
            TankModelId::DeLeopard1A1 => {
                // Rear wire bustle basket
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -25.2, -10.0, 6.2, 20.0, turret_lift + 0.5, hex_hsla(0x192028, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -25.2, -10.0, 6.2, 20.0, turret_lift + 0.5, 1.3, ink(0.95));

                let t_poly: [(f32, f32); 10] = [
                    (19.0, -6.5), (19.0, 6.5), (11.5, 14.5), (-1.5, 16.0), (-13.5, 13.5),
                    (-19.5, 9.2), (-19.5, -9.2), (-13.5, -13.5), (-1.5, -16.0), (11.5, -14.5),
                ];
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift + 2.3, palette.hull_dark);
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift + 2.3, 1.3, ink(0.92));
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                if realistic_paint {
                    paint_flecktarn_turret(self, window, tank, turret_lift);
                }
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, ink(0.96));

                // Cast roof highlight + twin hatches + rangefinder blisters
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &[(12.5, -5.0), (12.5, 5.0), (1.0, 10.5), (-11.0, 8.2), (-11.0, -8.2), (1.0, -10.5)], turret_lift, palette.hull_top.opacity(0.32));
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.0, 5.8, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.0, -6.0, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 4.8 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 4.8 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.94));
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.4 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.4 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.92));
                draw_smoke_banks(self, window, tank, tc, ts, -9.5, 13.5, turret_lift);
            }

            // =================================================================
            // DE 2: LEOPARD 1A5 — Bolted turret armor + EMES-18 thermal doghouse
            // =================================================================
            TankModelId::DeLeopard1A5 => {
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -25.8, -10.2, 6.4, 20.4, turret_lift + 0.5, hex_hsla(0x192028, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -25.8, -10.2, 6.4, 20.4, turret_lift + 0.5, 1.3, ink(0.95));

                let t_poly: [(f32, f32); 10] = [
                    (19.5, -6.8), (19.5, 6.8), (11.5, 15.2), (-2.0, 16.5), (-14.0, 14.0),
                    (-19.8, 9.5), (-19.8, -9.5), (-14.0, -14.0), (-2.0, -16.5), (11.5, -15.2),
                ];
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift + 2.4, palette.hull_dark);
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift + 2.4, 1.3, ink(0.92));
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                if realistic_paint {
                    paint_flecktarn_turret(self, window, tank, turret_lift);
                }
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, ink(0.96));

                // Bolted applique cheek armor plates on both sides
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -8.5, -16.8, 17.5, 3.0, turret_lift - 0.3, palette.hull_top.opacity(0.55));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -8.5, -16.8, 17.5, 3.0, turret_lift - 0.3, 1.2, ink(0.94));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -8.5, 13.8, 17.5, 3.0, turret_lift - 0.3, palette.hull_top.opacity(0.55));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -8.5, 13.8, 17.5, 3.0, turret_lift - 0.3, 1.2, ink(0.94));

                // EMES-18 thermal sight doghouse (right-front roof!)
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.2, 4.5, 7.6, 5.8, turret_lift - 0.8, hex_hsla(0x161f29, 0.98));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.2, 4.5, 7.6, 5.8, turret_lift - 0.8, 1.2, ink(0.96));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 13.5, 5.5, 1.5, 3.8, turret_lift - 0.8, hex_hsla(0x38bdf8, 0.88));

                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 5.8, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.2, -6.0, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 4.8 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 4.8 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.94));
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.4 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.4 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.92));
                draw_smoke_banks(self, window, tank, tc, ts, -9.5, 14.2, turret_lift);
            }

            // =================================================================
            // DE 3: LEOPARD 1A3 — Angular welded spaced-armor wedge turret!
            // =================================================================
            TankModelId::DeLeopard1A3 => {
                // Rear welded stowage bustle
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -26.5, -11.5, 6.2, 23.0, turret_lift + 0.5, hex_hsla(0x192028, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -26.5, -11.5, 6.2, 23.0, turret_lift + 0.5, 1.3, ink(0.95));

                // Iconic sharp angular welded 1A3 turret
                let t_poly: [(f32, f32); 8] = [
                    (22.0, -5.8), (22.0, 5.8), (9.5, 16.5), (-14.5, 15.8),
                    (-20.8, 11.8), (-20.8, -11.8), (-14.5, -15.8), (9.5, -16.5),
                ];
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift + 2.4, palette.hull_dark);
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift + 2.4, 1.3, ink(0.92));
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                if realistic_paint {
                    paint_flecktarn_turret(self, window, tank, turret_lift);
                }
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.6, ink(0.96));

                // Welded wedge cheek facet highlights
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &[(20.8, -5.4), (9.2, -15.5), (2.5, -13.0), (14.5, -4.5)], turret_lift, palette.hull_top.opacity(0.46));
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &[(20.8, 5.4), (9.2, 15.5), (2.5, 13.0), (14.5, 4.5)], turret_lift, palette.hull_top.opacity(0.46));

                // PZB-200 / gunner optic hood + hatches
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.5, 4.8, 6.2, 4.6, turret_lift - 0.5, hex_hsla(0x161f29, 0.96));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.5, 4.8, 6.2, 4.6, turret_lift - 0.5, 1.1, ink(0.94));
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 5.8, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.5, -6.0, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 4.8 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 4.8 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.94));
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.4 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.4 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.92));
                draw_smoke_banks(self, window, tank, tc, ts, -9.5, 14.2, turret_lift);
            }

            // =================================================================
            // DE 4: MARDER 1A3 — Compact autocannon turret + side MILAN/TOW pod
            // =================================================================
            TankModelId::DeMarder1a3 => {
                // Compact angular Marder 2-man turret
                let t_poly: [(f32, f32); 8] = [
                    (12.5, -5.2), (12.5, 5.2), (5.5, 10.5), (-10.0, 10.2),
                    (-13.0, 7.2), (-13.0, -7.2), (-10.0, -10.2), (5.5, -10.5),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 2.3, palette.hull_dark, palette.turret, 1.6);

                // Top roof bevel
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -8.2, -7.0, 15.0, 14.0, turret_lift, palette.hull_top.opacity(0.38));

                // Side-mounted MILAN / TOW ATGM launch tube pod (right flank!)
                let pod_lift = turret_lift - 1.4;
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -6.0, 9.8, 17.5, 4.4, pod_lift + 1.4, palette.hull_dark);
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -6.0, 9.8, 17.5, 4.4, pod_lift, hex_hsla(0x2d3a2f, 0.98));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -6.0, 9.8, 17.5, 4.4, pod_lift, 1.4, ink(0.96));
                // Dark front launch nozzle + sight box
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 9.8, 10.6, 2.0, 2.8, pod_lift, hex_hsla(0x0d1217, 0.98));

                // Commander & gunner hatches + PERI optic
                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.0, 4.2, turret_lift);
                let gnr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, -4.5, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 3.6 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 3.6 * self.zoom, (1.1 * self.zoom).max(0.8), ink(0.94));
                fill_screen_circle_quad(window, gnr.x.into(), gnr.y.into(), 3.4 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, gnr.x.into(), gnr.y.into(), 3.4 * self.zoom, (1.1 * self.zoom).max(0.8), ink(0.92));
                draw_smoke_banks(self, window, tank, tc, ts, 5.5, 8.0, turret_lift);
            }

            // =================================================================
            // DE 5: LEOPARD 2A5 — Dark slate-charcoal + sharp SPITZKEIL arrowhead!
            // =================================================================
            TankModelId::DeLeopard2A5 => {
                // Rear bustle stowage rack
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -30.5, -13.2, 5.8, 26.4, turret_lift + 0.5, hex_hsla(0x161c24, 0.94));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -30.5, -13.2, 5.8, 26.4, turret_lift + 0.5, 1.3, ink(0.96));

                // Iconic sharp Spitzkeil arrowhead wedge turret!
                let t_poly: [(f32, f32); 8] = [
                    (27.2, -5.2), (27.2, 5.2), (12.0, 19.2), (-23.8, 16.8),
                    (-25.2, 13.5), (-25.2, -13.5), (-23.8, -16.8), (12.0, -19.2),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 2.6, palette.hull_dark, palette.turret, 1.7);

                // Dramatic Spitzkeil arrowhead cheek bevel plates (crisp technical facets!)
                let wedge_l = [(26.2, -5.0), (12.0, -18.2), (4.2, -15.4), (17.5, -4.4)];
                let wedge_r = [(26.2, 5.0), (12.0, 18.2), (4.2, 15.4), (17.5, 4.4)];
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &wedge_l, turret_lift, palette.hull_top.opacity(0.62));
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &wedge_l, turret_lift, 1.2, ink(0.88));
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &wedge_r, turret_lift, palette.hull_top.opacity(0.62));
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &wedge_r, turret_lift, 1.2, ink(0.88));

                // Rear bustle blow-off hatch + EMES-15 sight + PERI-R17A2 panoramic sight
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -22.8, -11.5, 11.5, 23.0, turret_lift, palette.hull_top.opacity(0.34));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -22.8, -11.5, 11.5, 23.0, turret_lift, 1.1, ink(0.82));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.2, 6.2, 6.2, 5.0, turret_lift - 0.5, hex_hsla(0x11171f, 0.96));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.2, 6.2, 6.2, 5.0, turret_lift - 0.5, 1.1, ink(0.95));

                let peri = self.w2s_rot(tank.x, tank.y, tank.turret_angle, 3.0, -7.8, turret_lift - 0.8);
                fill_screen_circle_quad(window, peri.x.into(), peri.y.into(), 3.4 * self.zoom, hex_hsla(0x121922, 0.98));
                stroke_screen_circle_quad(window, peri.x.into(), peri.y.into(), 3.4 * self.zoom, (1.1 * self.zoom).max(0.8), hex_hsla(0x38bdf8, 0.88));

                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.5, 6.8, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -5.0, -7.2, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 4.6 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 4.6 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.94));
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.4 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.4 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.92));
                draw_smoke_banks(self, window, tank, tc, ts, -10.0, 15.8, turret_lift);
            }

            // =================================================================
            // DE 6: LEOPARD 2A4 — Iconic flat-front boxy vertical turret!
            // =================================================================
            TankModelId::DeLeopard2A4 => {
                // Rear bustle basket
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -29.8, -13.5, 5.8, 27.0, turret_lift + 0.5, hex_hsla(0x192028, 0.92));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -29.8, -13.5, 5.8, 27.0, turret_lift + 0.5, 1.3, ink(0.95));

                // Iconic flat-front vertical boxy Leopard 2A4 turret!
                let t_poly: [(f32, f32); 6] = [
                    (20.8, -17.8), (20.8, 17.8), (-23.2, 16.8),
                    (-24.6, 13.8), (-24.6, -13.8), (-23.2, -16.8),
                ];
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift + 2.6, palette.hull_dark);
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift + 2.6, 1.4, ink(0.94));
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, palette.turret);
                if realistic_paint {
                    paint_flecktarn_turret(self, window, tank, turret_lift);
                }
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 1.7, ink(0.96));

                // Signature recessed EMES-15 gunner sight cutout on right-front corner!
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 13.8, 7.6, 7.2, 7.6, turret_lift, hex_hsla(0x10161e, 0.96));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 13.8, 7.6, 7.2, 7.6, turret_lift, 1.3, ink(0.96));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 18.8, 9.0, 1.8, 4.8, turret_lift, hex_hsla(0x38bdf8, 0.88));

                // Flat roof highlight & rear blow-off hatch
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -21.8, -12.0, 11.2, 24.0, turret_lift, palette.hull_top.opacity(0.32));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -21.8, -12.0, 11.2, 24.0, turret_lift, 1.1, ink(0.80));

                let cmd = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.5, 6.8, turret_lift);
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -4.0, -7.2, turret_lift);
                fill_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 4.8 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, cmd.x.into(), cmd.y.into(), 4.8 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.94));
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.4 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.4 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.92));
                draw_smoke_banks(self, window, tank, tc, ts, -9.5, 15.6, turret_lift);
            }

            // =================================================================
            // DE 7: WIESEL 1A2 TOW — Tiny compact top mount + twin TOW launcher!
            // =================================================================
            TankModelId::DeWiesel1a2Tow => {
                // Compact circular open-top pintle ring
                let ring = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -1.0, 0.0, turret_lift + 1.4);
                fill_screen_circle_quad(window, ring.x.into(), ring.y.into(), 7.4 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ring.x.into(), ring.y.into(), 7.4 * self.zoom, (1.4 * self.zoom).max(1.0), ink(0.96));

                // Compact armored gun-shield / cradle mount
                let cradle_poly: [(f32, f32); 6] = [
                    (7.5, -5.5), (7.5, 5.5), (1.0, 7.6), (-7.8, 6.2), (-7.8, -6.2), (1.0, -7.6),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.turret_angle, &cradle_poly, turret_lift, 1.8, palette.hull_dark, palette.turret, 1.5);

                // Prominent twin TOW-2 launch tubes mounted cleanly on top!
                let tow_lift = turret_lift - 2.0;
                for &ty in &[-5.6, 1.2] {
                    self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -8.8, ty, 18.5, 4.4, tow_lift, palette.hull_top.opacity(0.92));
                    self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -8.8, ty, 18.5, 4.4, tow_lift, 1.4, ink(0.96));
                    // Front dark launch muzzle + rear exhaust cone
                    self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 8.2, ty + 0.7, 1.8, 3.0, tow_lift, hex_hsla(0x0d1217, 0.98));
                    self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -10.2, ty + 0.9, 1.6, 2.6, tow_lift, hex_hsla(0x1f2937, 0.95));
                }
                // Central thermal sight box between tubes
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 0.5, -1.6, 4.8, 3.2, tow_lift - 0.5, hex_hsla(0x141b23, 0.98));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 4.2, -1.0, 1.2, 2.0, tow_lift - 0.5, hex_hsla(0x38bdf8, 0.92));
            }

            // =================================================================
            // DE 8: LEOPARD 2A7+ — Sharp Spitzkeil arrowhead + FLW-200 RCWS!
            // =================================================================
            TankModelId::DeLeopard2A7Plus => {
                // Extended rear bustle stowage rack
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -31.5, -14.2, 6.4, 28.4, turret_lift + 0.5, hex_hsla(0x182028, 0.94));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -31.5, -14.2, 6.4, 28.4, turret_lift + 0.5, 1.4, ink(0.96));

                // Heavy modern Spitzkeil arrowhead turret with thickened bustle flanks
                let t_poly: [(f32, f32); 8] = [
                    (28.0, -5.4), (28.0, 5.4), (12.4, 20.0), (-24.4, 17.8),
                    (-25.8, 14.5), (-25.8, -14.5), (-24.4, -17.8), (12.4, -20.0),
                ];
                draw_extruded_poly(self, window, tank.x, tank.y, tank.turret_angle, &t_poly, turret_lift, 2.7, palette.hull_dark, palette.turret, 1.7);

                // Crisp Spitzkeil arrowhead cheek bevels
                let wedge_l = [(27.0, -5.0), (12.2, -19.0), (4.0, -16.0), (18.0, -4.4)];
                let wedge_r = [(27.0, 5.0), (12.2, 19.0), (4.0, 16.0), (18.0, 4.4)];
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &wedge_l, turret_lift, palette.hull_top.opacity(0.62));
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &wedge_l, turret_lift, 1.2, ink(0.88));
                fill_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &wedge_r, turret_lift, palette.hull_top.opacity(0.62));
                stroke_rot_poly_us_de(self, window, tank.x, tank.y, tank.turret_angle, &wedge_r, turret_lift, 1.2, ink(0.88));

                // Side modular bustle cheek boxes
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -21.0, -19.2, 15.5, 2.4, turret_lift, palette.hull_top.opacity(0.50));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -21.0, -19.2, 15.5, 2.4, turret_lift, 1.1, ink(0.92));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -21.0, 16.8, 15.5, 2.4, turret_lift, palette.hull_top.opacity(0.50));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -21.0, 16.8, 15.5, 2.4, turret_lift, 1.1, ink(0.92));

                // Rear blow-off panel + EMES-15 sight + PERI-R17A3 panoramic sight
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, -23.2, -12.0, 11.8, 24.0, turret_lift, palette.hull_top.opacity(0.36));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, -23.2, -12.0, 11.8, 24.0, turret_lift, 1.1, ink(0.84));
                self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.6, 6.4, 6.4, 5.2, turret_lift - 0.5, hex_hsla(0x11171f, 0.96));
                self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, 7.6, 6.4, 6.4, 5.2, turret_lift - 0.5, 1.1, ink(0.95));

                let peri = self.w2s_rot(tank.x, tank.y, tank.turret_angle, 3.8, -8.2, turret_lift - 0.8);
                fill_screen_circle_quad(window, peri.x.into(), peri.y.into(), 3.6 * self.zoom, hex_hsla(0x121922, 0.98));
                stroke_screen_circle_quad(window, peri.x.into(), peri.y.into(), 3.6 * self.zoom, (1.2 * self.zoom).max(0.8), hex_hsla(0x38bdf8, 0.92));

                // FLW-200 remote weapon station (RCWS) on turret roof!
                draw_rcws_unit(self, window, tank, -4.2, 6.8, turret_lift);
                // Loader hatch
                let ldr = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -5.2, -7.6, turret_lift);
                fill_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.5 * self.zoom, palette.hull_dark);
                stroke_screen_circle_quad(window, ldr.x.into(), ldr.y.into(), 4.5 * self.zoom, (1.2 * self.zoom).max(0.9), ink(0.94));
                draw_smoke_banks(self, window, tank, tc, ts, -10.0, 16.6, turret_lift);
            }

            _ => {}
        }
    }
}
