use crate::pipeline::vertex::VertexOut;

#[derive(Clone, Copy)]
enum Plane {
    LEFT, RIGHT, TOP, BOTTOM, NEAR, FAR,
}

fn inside(vertex: &VertexOut, plane: Plane) -> bool {
    let point = vertex.clip_position;
    match plane {
        Plane::LEFT => point.x >= -point.w,
        Plane::RIGHT => point.x <= point.w,
        Plane::BOTTOM => point.y >= -point.w,
        Plane::TOP => point.y <= point.w,
        Plane::NEAR => point.z >= -point.w,
        Plane::FAR => point.z <= point.w,
    }
}

fn intersect(a: &VertexOut, b: &VertexOut, plane: Plane) -> VertexOut {
    let a_pos = a.clip_position;
    let b_pos = b.clip_position;

    let (da, db) = match plane {
        Plane::LEFT   => (a_pos.x + a_pos.w, b_pos.x + b_pos.w),
        Plane::RIGHT  => (a_pos.x - a_pos.w, b_pos.x - b_pos.w),
        Plane::BOTTOM => (a_pos.y + a_pos.w, b_pos.y + b_pos.w),
        Plane::TOP    => (a_pos.y - a_pos.w, b_pos.y - b_pos.w),
        Plane::NEAR   => (a_pos.z + a_pos.w, b_pos.z + b_pos.w),
        Plane::FAR    => (a_pos.z - a_pos.w, b_pos.z - b_pos.w),
    };

    let t = da / (da - db);

    let mut intersect_clip = a_pos.lerp(b_pos, t);
    let intersect_normal = a.normal.lerp(b.normal, t);
    let intersect_uv = a.uv.lerp(b.uv, t);

    match plane {
        Plane::LEFT   => intersect_clip.x = -intersect_clip.w,
        Plane::RIGHT  => intersect_clip.x = intersect_clip.w,
        Plane::BOTTOM => intersect_clip.y = -intersect_clip.w,
        Plane::TOP    => intersect_clip.y = intersect_clip.w,
        Plane::NEAR   => intersect_clip.z = -intersect_clip.w,
        Plane::FAR    => intersect_clip.z = intersect_clip.w,
    }

    VertexOut {
        clip_position: intersect_clip,
        normal: intersect_normal,
        uv: intersect_uv,
    }
}

pub fn clip_triangle(triangle: [VertexOut; 3]) -> Vec<[VertexOut; 3]> {
    let mut result = vec![triangle];
    let planes = [Plane::LEFT, Plane::RIGHT, Plane::BOTTOM, Plane::TOP, Plane::NEAR, Plane::FAR];

    for plane in planes {
        let mut next_triangles = Vec::new();
        for tri in result {
            let (v0, v1, v2) = (tri[0], tri[1], tri[2]);

            let in0 = inside(&v0, plane);
            let in1 = inside(&v1, plane);
            let in2 = inside(&v2, plane);

            match (in0, in1, in2) {
                (true, true, true) => next_triangles.push([v0, v1, v2]),
                (true, true, false) => {
                    let i0 = intersect(&v1, &v2, plane);
                    let i1 = intersect(&v2, &v0, plane);
                    next_triangles.push([v0, v1, i0]);
                    next_triangles.push([v0, i0, i1]);
                }
                (true, false, true) => {
                    let i0 = intersect(&v0, &v1, plane);
                    let i1 = intersect(&v1, &v2, plane);
                    next_triangles.push([v0, i0, v2]);
                    next_triangles.push([i0, i1, v2]);
                }
                (false, true, true) => {
                    let i0 = intersect(&v0, &v1, plane);
                    let i1 = intersect(&v2, &v0, plane);
                    next_triangles.push([i0, v1, v2]);
                    next_triangles.push([i0, v2, i1]);
                }
                (true, false, false) => {
                    let i0 = intersect(&v0, &v1, plane);
                    let i1 = intersect(&v2, &v0, plane);
                    next_triangles.push([v0, i0, i1]);
                }
                (false, true, false) => {
                    let i0 = intersect(&v0, &v1, plane);
                    let i1 = intersect(&v1, &v2, plane);
                    next_triangles.push([i0, v1, i1]);
                }
                (false, false, true) => {
                    let i0 = intersect(&v1, &v2, plane);
                    let i1 = intersect(&v2, &v0, plane);
                    next_triangles.push([i1, i0, v2]);
                }
                (false, false, false) => {}
            }
        }
        result = next_triangles;
        if result.is_empty() { break; }
    }
    result
}
