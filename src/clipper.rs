use crate::mesh_old::Vertex;

#[derive(Default, Clone)]
struct Polygon {
    // a Polygon is one continuous shape, i.e. there is no need for connection info, because
    // it essentially each vertex is simply connected to the next one.
    vertices: Vec<Vertex>,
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

fn inside(vertex: &Vertex, plane: Plane) -> bool {
    let point = vertex.position;
    match plane {
        Plane::LEFT => point.x >= -point.w,
        Plane::RIGHT => point.x <= point.w,
        Plane::BOTTOM => point.y >= -point.w,
        Plane::TOP => point.y <= point.w,
        Plane::NEAR => point.z >= -point.w,
        Plane::FAR => point.z <= point.w,
    }
}

fn intersect(a: &Vertex, b: &Vertex, plane: Plane) -> Vertex {
    let a_pos = a.position;
    let b_pos = b.position;

    let (da, db) = match plane {
        Plane::LEFT => (a_pos.x + a_pos.w, b_pos.x + b_pos.w),
        Plane::RIGHT => (a_pos.x - a_pos.w, b_pos.x - b_pos.w),
        Plane::BOTTOM => (a_pos.y + a_pos.w, b_pos.y + b_pos.w),
        Plane::TOP => (a_pos.y - a_pos.w, b_pos.y - b_pos.w),
        Plane::NEAR => (a_pos.z + a_pos.w, b_pos.z + b_pos.w),
        Plane::FAR => (a_pos.z - a_pos.w, b_pos.z - b_pos.w),
    };

    let t = da / (da - db);

    // Interpolate all vertex attributes
    let mut intersect_pos = a_pos + (b_pos + a_pos * -1.0) * t;
    let intersect_normal = a.normal + (b.normal + a.normal * -1.0) * t;
    let intersect_uv = a.uv + (b.uv + a.uv * -1.0) * t;
    let intersect_world = a.world_position + (b.world_position - a.world_position) * t;
    let intersect_clip = a.clip_position + (b.clip_position - a.clip_position) * t;

    // let intersect_color = a.color + (b.color + a.color * -1.0) * t;

    // Ensure accurate plane coordinate due to floating point precision
    match plane {
        Plane::LEFT => intersect_pos.x = -intersect_pos.w,
        Plane::RIGHT => intersect_pos.x = intersect_pos.w,
        Plane::BOTTOM => intersect_pos.y = -intersect_pos.w,
        Plane::TOP => intersect_pos.y = intersect_pos.w,
        Plane::NEAR => intersect_pos.z = -intersect_pos.w,
        Plane::FAR => intersect_pos.z = intersect_pos.w,
    }

    Vertex {
        position: intersect_pos,
        world_position: intersect_world,
        clip_position: intersect_clip,
        normal: intersect_normal,
        uv: intersect_uv,
        // color: intersect_color,
    }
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
            let a = &current_polygon.vertices[i];
            let b = &current_polygon.vertices[(i + 1) % len];

            let a_inside = inside(a, plane);
            let b_inside = inside(b, plane);

            if a_inside && b_inside {
                // Both inside: output the second vertex
                next_polygon.vertices.push(b.clone());
            } else if a_inside && !b_inside {
                // First inside, second outside: output intersection
                next_polygon.vertices.push(intersect(a, b, plane));
            } else if !a_inside && b_inside {
                // First outside, second inside: output intersection and second vertex
                next_polygon.vertices.push(intersect(a, b, plane));
                next_polygon.vertices.push(b.clone());
            }
            // Both outside: output nothing
        }
        current_polygon = next_polygon;
    }

    current_polygon
}

/// Clips a triangle and returns a list of triangles that represent the result.
/// Sutherland-Hodgman can turn a triangle into a polygon with more than 3 vertices.
/// This function triangulates the resulting polygon using fan triangulation.
pub fn clip_triangle(triangle: (Vertex, Vertex, Vertex)) -> Vec<(Vertex, Vertex, Vertex)> {



    let input = Polygon {
        vertices: vec![
            triangle.0,
            triangle.1,
            triangle.2,
        ],
    };

    let clipped = sutherland_hodgman(input);

    if clipped.vertices.len() < 3 {
        return Vec::new();
    }

    let mut triangles = Vec::new();
    // Fan triangulation: (v0, v1, v2), (v0, v2, v3), (v0, v3, v4)...
    for i in 1..clipped.vertices.len() - 1 {
        triangles.push((
            clipped.vertices[0].clone(),
            clipped.vertices[i].clone(),
            clipped.vertices[i + 1].clone(),
        ));
    }

    triangles

}
