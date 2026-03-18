use crate::oovm::Vec4;

#[derive(Default, Clone)]
struct Polygon {
    // a Polygon is one continuous shape, i.e. there is no need for connection info, because
    // it essentially each vertex is simply connected to the next one.
    vertices: Vec<Vec4>,
}

#[derive(Clone, Copy)]
enum Plane {
    LEFT,
    RIGHT,
    TOP,
    BOTTOM,
    NEAR,
    FAR,
}

fn inside(point: Vec4, plane: Plane) -> bool {
    match plane {
        Plane::LEFT => point.x >= -point.w,
        Plane::RIGHT => point.x <= point.w,
        Plane::BOTTOM => point.y >= -point.w,
        Plane::TOP => point.y <= point.w,
        Plane::NEAR => point.z >= -point.w,
        Plane::FAR => point.z <= point.w,
    }
}

fn intersect(a: Vec4, b: Vec4, plane: Plane) -> Vec4 {
    let (da, db) = match plane {
        Plane::LEFT => (a.x + a.w, b.x + b.w),
        Plane::RIGHT => (a.x - a.w, b.x - b.w),
        Plane::BOTTOM => (a.y + a.w, b.y + b.w),
        Plane::TOP => (a.y - a.w, b.y - b.w),
        Plane::NEAR => (a.z + a.w, b.z + b.w),
        Plane::FAR => (a.z - a.w, b.z - b.w),
    };

    let t = da / (da - db);
    let mut intersect_point = a + (b + a * -1.0) * t;

    // Ensure accurate plane coordinate due to floating point precision
    match plane {
        Plane::LEFT => intersect_point.x = -intersect_point.w,
        Plane::RIGHT => intersect_point.x = intersect_point.w,
        Plane::BOTTOM => intersect_point.y = -intersect_point.w,
        Plane::TOP => intersect_point.y = intersect_point.w,
        Plane::NEAR => intersect_point.z = -intersect_point.w,
        Plane::FAR => intersect_point.z = intersect_point.w,
    }
    intersect_point
}

fn sutherland_hodgman(input_polygon: Polygon) -> Polygon {
    let planes = [
        Plane::LEFT,
        Plane::RIGHT,
        Plane::BOTTOM,
        Plane::TOP,
        Plane::NEAR,
        Plane::FAR,
    ];
    let mut current_polygon = input_polygon;

    for &plane in &planes {
        if current_polygon.vertices.is_empty() {
            break;
        }

        let mut next_polygon = Polygon::default();
        let len = current_polygon.vertices.len();

        for i in 0..len {
            let a = current_polygon.vertices[i];
            let b = current_polygon.vertices[(i + 1) % len];

            let a_inside = inside(a, plane);
            let b_inside = inside(b, plane);

            if a_inside && b_inside {
                next_polygon.vertices.push(b);
            } else if a_inside && !b_inside {
                next_polygon.vertices.push(intersect(a, b, plane));
            } else if !a_inside && b_inside {
                next_polygon.vertices.push(intersect(a, b, plane));
                next_polygon.vertices.push(b);
            }
        }
        current_polygon = next_polygon;
    }

    current_polygon
}

/// Clips a triangle and returns a list of triangles that represent the result.
/// Sutherland-Hodgman can turn a triangle into a polygon with more than 3 vertices.
/// This function triangulates the resulting polygon using fan triangulation.
pub fn clip_triangle(v1: Vec4, v2: Vec4, v3: Vec4) -> Vec<[Vec4; 3]> {
    let input = Polygon {
        vertices: vec![v1, v2, v3],
    };

    let clipped = sutherland_hodgman(input);

    if clipped.vertices.len() < 3 {
        return Vec::new();
    }

    let mut triangles = Vec::new();
    // Fan triangulation: (v0, v1, v2), (v0, v2, v3), (v0, v3, v4)...
    for i in 1..clipped.vertices.len() - 1 {
        triangles.push([
            clipped.vertices[0],
            clipped.vertices[i],
            clipped.vertices[i + 1],
        ]);
    }

    triangles
}

