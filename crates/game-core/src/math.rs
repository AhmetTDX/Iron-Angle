use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

use crate::config::Obstacle;
use crate::protocol::ArmorFace;

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };

    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn from_angle(angle: f32) -> Self {
        Self {
            x: angle.cos(),
            y: angle.sin(),
        }
    }

    pub fn add(self, other: Vec2) -> Vec2 {
        Vec2::new(self.x + other.x, self.y + other.y)
    }

    pub fn sub(self, other: Vec2) -> Vec2 {
        Vec2::new(self.x - other.x, self.y - other.y)
    }

    pub fn scale(self, s: f32) -> Vec2 {
        Vec2::new(self.x * s, self.y * s)
    }

    pub fn dot(self, other: Vec2) -> f32 {
        self.x * other.x + self.y * other.y
    }

    pub fn len_sq(self) -> f32 {
        self.x * self.x + self.y * self.y
    }

    pub fn len(self) -> f32 {
        self.x.hypot(self.y)
    }

    pub fn normalized(self) -> Vec2 {
        let l = self.len();
        if l < 1e-8 {
            Vec2::ZERO
        } else {
            Vec2::new(self.x / l, self.y / l)
        }
    }

    pub fn dist_to(self, other: Vec2) -> f32 {
        (other.x - self.x).hypot(other.y - self.y)
    }

    pub fn angle(self) -> f32 {
        self.y.atan2(self.x)
    }
}

#[inline]
pub fn clamp(v: f32, min: f32, max: f32) -> f32 {
    if v < min {
        min
    } else if v > max {
        max
    } else {
        v
    }
}

#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
pub fn normalize_angle(a: f32) -> f32 {
    let mut r = (a + PI) % TAU;
    if r < 0.0 {
        r += TAU;
    }
    r - PI
}

#[inline]
pub fn angle_diff(from: f32, to: f32) -> f32 {
    normalize_angle(to - from)
}

#[inline]
pub fn move_angle_towards(current: f32, target: f32, max_step: f32) -> f32 {
    let diff = angle_diff(current, target);
    if diff.abs() <= max_step {
        normalize_angle(target)
    } else {
        normalize_angle(current + diff.signum() * max_step)
    }
}

#[inline]
pub fn dist(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    (bx - ax).hypot(by - ay)
}

#[inline]
pub fn rad_to_deg(r: f32) -> f32 {
    r * (180.0 / PI)
}

#[inline]
pub fn deg_to_rad(d: f32) -> f32 {
    d * (PI / 180.0)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AabbHit {
    pub t: f32,
    pub nx: f32,
    pub ny: f32,
    pub hit_x: f32,
    pub hit_y: f32,
}

/// Ray/Segment vs AABB intersection using the slab method.
/// Returns earliest hit for `t in [0, 1]` with outward unit normal, or `None`.
pub fn segment_vs_aabb(
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
) -> Option<AabbHit> {
    let dx = x1 - x0;
    let dy = y1 - y0;

    let mut t_min: f32 = 0.0;
    let mut t_max: f32 = 1.0;
    let mut nx: f32 = 0.0;
    let mut ny: f32 = 0.0;

    if dx.abs() < 1e-8 {
        if x0 < min_x || x0 > max_x {
            return None;
        }
    } else {
        let inv_dx = 1.0 / dx;
        let mut t1 = (min_x - x0) * inv_dx;
        let mut t2 = (max_x - x0) * inv_dx;
        let mut hit_nx = -1.0;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
            hit_nx = 1.0;
        }
        if t1 > t_min {
            t_min = t1;
            nx = hit_nx;
            ny = 0.0;
        }
        if t2 < t_max {
            t_max = t2;
        }
        if t_min > t_max {
            return None;
        }
    }

    if dy.abs() < 1e-8 {
        if y0 < min_y || y0 > max_y {
            return None;
        }
    } else {
        let inv_dy = 1.0 / dy;
        let mut t1 = (min_y - y0) * inv_dy;
        let mut t2 = (max_y - y0) * inv_dy;
        let mut hit_ny = -1.0;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
            hit_ny = 1.0;
        }
        if t1 > t_min {
            t_min = t1;
            nx = 0.0;
            ny = hit_ny;
        }
        if t2 < t_max {
            t_max = t2;
        }
        if t_min > t_max {
            return None;
        }
    }

    // If segment started strictly inside the AABB, compute nearest exit face fallback
    if nx == 0.0 && ny == 0.0 {
        let dist_left = (x0 - min_x).abs();
        let dist_right = (max_x - x0).abs();
        let dist_top = (y0 - min_y).abs();
        let dist_bot = (max_y - y0).abs();
        let m = dist_left.min(dist_right).min(dist_top).min(dist_bot);
        if m == dist_left {
            nx = -1.0;
        } else if m == dist_right {
            nx = 1.0;
        } else if m == dist_top {
            ny = -1.0;
        } else {
            ny = 1.0;
        }
    }

    Some(AabbHit {
        t: t_min,
        nx,
        ny,
        hit_x: x0 + dx * t_min,
        hit_y: y0 + dy * t_min,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObbHit {
    pub t: f32,
    pub hit_x: f32,
    pub hit_y: f32,
    pub world_nx: f32,
    pub world_ny: f32,
    pub local_nx: f32,
    pub local_ny: f32,
    pub face: ArmorFace,
}

/// Segment vs Oriented Bounding Box (Tank Hull).
/// Local space: +X is tank front, -X is rear, +Y is right, -Y is left.
#[allow(clippy::too_many_arguments)]
pub fn segment_vs_obb(
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    cx: f32,
    cy: f32,
    angle: f32,
    hx: f32,
    hy: f32,
) -> Option<ObbHit> {
    let cos = angle.cos();
    let sin = angle.sin();

    // Transform segment endpoints into OBB local space
    let rel0_x = x0 - cx;
    let rel0_y = y0 - cy;
    let lx0 = rel0_x * cos + rel0_y * sin;
    let ly0 = -rel0_x * sin + rel0_y * cos;

    let rel1_x = x1 - cx;
    let rel1_y = y1 - cy;
    let lx1 = rel1_x * cos + rel1_y * sin;
    let ly1 = -rel1_x * sin + rel1_y * cos;

    let hit = segment_vs_aabb(lx0, ly0, lx1, ly1, -hx, -hy, hx, hy)?;

    // Transform local normal back to world space
    let world_nx = hit.nx * cos - hit.ny * sin;
    let world_ny = hit.nx * sin + hit.ny * cos;

    let face = if hit.nx > 0.5 {
        ArmorFace::Front
    } else if hit.nx < -0.5 {
        ArmorFace::Rear
    } else {
        ArmorFace::Side
    };

    Some(ObbHit {
        t: hit.t,
        hit_x: x0 + (x1 - x0) * hit.t,
        hit_y: y0 + (y1 - y0) * hit.t,
        world_nx,
        world_ny,
        local_nx: hit.nx,
        local_ny: hit.ny,
        face,
    })
}

/// Returns the 4 world-space corners of an OBB.
pub fn get_obb_corners(cx: f32, cy: f32, angle: f32, hx: f32, hy: f32) -> [Vec2; 4] {
    let cos = angle.cos();
    let sin = angle.sin();
    let fx = cos * hx;
    let fy = sin * hx;
    let rx = -sin * hy;
    let ry = cos * hy;

    [
        Vec2::new(cx + fx + rx, cy + fy + ry),
        Vec2::new(cx + fx - rx, cy + fy - ry),
        Vec2::new(cx - fx - rx, cy - fy - ry),
        Vec2::new(cx - fx + rx, cy - fy + ry),
    ]
}

fn project_poly(corners: &[Vec2; 4], ax: f32, ay: f32) -> (f32, f32) {
    let p0 = corners[0].x * ax + corners[0].y * ay;
    let mut min = p0;
    let mut max = p0;
    for c in &corners[1..] {
        let p = c.x * ax + c.y * ay;
        if p < min {
            min = p;
        }
        if p > max {
            max = p;
        }
    }
    (min, max)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mtv {
    pub push_x: f32,
    pub push_y: f32,
}

/// Exact 2D SAT minimum translation vector separating polygon A from polygon B.
/// Returns `Some(Mtv)` to push A out of B, or `None` if separated.
pub fn resolve_convex_polys(
    corners_a: &[Vec2; 4],
    center_a: Vec2,
    corners_b: &[Vec2; 4],
    center_b: Vec2,
    axes: &[Vec2; 4],
) -> Option<Mtv> {
    let mut min_overlap = f32::INFINITY;
    let mut best_ax = 0.0;
    let mut best_ay = 0.0;

    for axis in axes {
        let (min_a, max_a) = project_poly(corners_a, axis.x, axis.y);
        let (min_b, max_b) = project_poly(corners_b, axis.x, axis.y);
        let overlap = max_a.min(max_b) - min_a.max(min_b);
        if overlap <= 0.0 {
            return None;
        }
        if overlap < min_overlap {
            min_overlap = overlap;
            best_ax = axis.x;
            best_ay = axis.y;
        }
    }

    // Ensure push points from B toward A
    let dir_x = center_a.x - center_b.x;
    let dir_y = center_a.y - center_b.y;
    if dir_x * best_ax + dir_y * best_ay < 0.0 {
        best_ax = -best_ax;
        best_ay = -best_ay;
    }

    Some(Mtv {
        push_x: best_ax * min_overlap,
        push_y: best_ay * min_overlap,
    })
}

pub fn resolve_obb_vs_aabb(
    cx: f32,
    cy: f32,
    angle: f32,
    hx: f32,
    hy: f32,
    rect: &Obstacle,
) -> Option<Mtv> {
    let corners_a = get_obb_corners(cx, cy, angle, hx, hy);
    let corners_b = [
        Vec2::new(rect.x, rect.y),
        Vec2::new(rect.x + rect.w, rect.y),
        Vec2::new(rect.x + rect.w, rect.y + rect.h),
        Vec2::new(rect.x, rect.y + rect.h),
    ];
    let cos = angle.cos();
    let sin = angle.sin();
    let axes = [
        Vec2::new(cos, sin),
        Vec2::new(-sin, cos),
        Vec2::new(1.0, 0.0),
        Vec2::new(0.0, 1.0),
    ];
    resolve_convex_polys(
        &corners_a,
        Vec2::new(cx, cy),
        &corners_b,
        Vec2::new(rect.x + rect.w * 0.5, rect.y + rect.h * 0.5),
        &axes,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn resolve_obb_vs_obb(
    ax: f32,
    ay: f32,
    a_angle: f32,
    bx: f32,
    by: f32,
    b_angle: f32,
    hx: f32,
    hy: f32,
) -> Option<Mtv> {
    let corners_a = get_obb_corners(ax, ay, a_angle, hx, hy);
    let corners_b = get_obb_corners(bx, by, b_angle, hx, hy);
    let cos_a = a_angle.cos();
    let sin_a = a_angle.sin();
    let cos_b = b_angle.cos();
    let sin_b = b_angle.sin();
    let axes = [
        Vec2::new(cos_a, sin_a),
        Vec2::new(-sin_a, cos_a),
        Vec2::new(cos_b, sin_b),
        Vec2::new(-sin_b, cos_b),
    ];
    resolve_convex_polys(
        &corners_a,
        Vec2::new(ax, ay),
        &corners_b,
        Vec2::new(bx, by),
        &axes,
    )
}

pub fn has_line_of_sight(x0: f32, y0: f32, x1: f32, y1: f32, obstacles: &[Obstacle]) -> bool {
    for o in obstacles {
        if !o.blocks_shells {
            continue;
        }
        if segment_vs_aabb(x0, y0, x1, y1, o.x, o.y, o.x + o.w, o.y + o.h).is_some() {
            return false;
        }
    }
    true
}
