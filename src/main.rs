use macroquad::prelude::*;

trait Drawable {
    fn draw(&self);
}

struct Boid {
    position: Vec2, // Center of triangle
    orientation: f32, // Angle in radians
    velocity: Vec2,
    width: f32,
    height: f32,
    color: Color,

    boid_radius: f32,
    min_distance: f32,
}

impl Boid {
    fn get_triangle_vertices(&self) -> [Vec2; 3] {
        let cos_t = self.orientation.cos();
        let sin_t = self.orientation.sin();
        let half_width = self.width / 2.0;
        let half_height = self.height / 2.0;

        let local = [
            vec2(-half_height,  -half_width), // arrière gauche
            vec2(-half_height,  half_width), // arrière droite
            vec2( half_height, 0.0), // pointe vers la droite
        ];

        // Rotation puis translation vers la position monde
        local.map(|p| {
            let rotated = vec2(
                p.x * cos_t - p.y * sin_t,
                p.x * sin_t + p.y * cos_t,
            );
            self.position + rotated
        })
    }

    fn velocity_to_point(&self, v: Vec2) -> Vec2 {
        let orientation = (v.y - self.position.y).atan2(v.x - self.position.x);
        return vec2(orientation.cos(), orientation.sin()) * 100.0;
    }

    fn point_inside_surface(&self, center: Vec2, point: Vec2, radius: f32) -> bool {
        return (center.x - point.x).powi(2) + (center.y - point.y).powi(2) < radius.powi(2)
    }
    
    fn get_nearby_boids(&self, boids: Vec<Boid>) -> Vec<Boid> {
        let mut res: Vec<Boid> = Vec::new();
        for elem_boid in boids{
            if self.point_inside_surface(elem_boid.position, self.position, self.boid_radius) {
                res.push(elem_boid);
            };
        }
        return res;
    }

    fn get_centroid(&self, boids: Vec<Boid>) -> Vec2 {
        let mut total_x = 0.0;
        let mut total_y = 0.0;
        let neighbors = self.get_nearby_boids(boids);
        let neighbors_len = neighbors.len();
        for boid in neighbors {
            total_x += boid.position.x;
            total_y += boid.position.y;
        }
        return vec2(total_x/neighbors_len as f32, total_y/neighbors_len as f32);
    }

    fn get_min_distance_position_velocity(&self, boids: Vec<Boid>) -> Vec2 {
        // Get nearby boids
        // let neighbors = self.get_nearby_boids(boids);
        let mut result_vec2 = vec2(0.0, 0.0);
        for boid in boids {
            if self.point_inside_surface(boid.position, self.position, self.min_distance) {
                // Get closest point to go towards to
                result_vec2 += self.velocity_to_point(vec2(0.0, 0.0)) // Get out of min dist area
            }
        }
        // Calculate vec2 result
        return result_vec2;
    }

    fn get_mean_position_velocity(&self, boids: Vec<Boid>) -> Vec2 {
        let centroid = self.get_centroid(boids);
        let angle_to_centroid = (self.position.y - centroid.y).atan2(self.position.x - centroid.x);

        return vec2(0.0, 0.0);
    }

    fn get_mean_orientation_velocity(&self, boids: Vec<Boid>) -> Vec2 {
        

        return vec2(0.0, 0.0);
    }

}

impl Drawable for Boid {

    fn draw(&self) {
        let [v1, v2, v3] = self.get_triangle_vertices();
        draw_triangle(
            v1,
            v2,
            v3,
            self.color,
        );
    }
}

fn prepare_boids(number_agents: usize) -> Vec<Boid> {
    let mut boids: Vec<Boid> = Vec::with_capacity(number_agents);
    for _ in 0..number_agents {
        boids.push(Boid {
            position: vec2(rand::gen_range(0.0, screen_width()), rand::gen_range(0.0, screen_height())),
            width: 10.0,
            height: 10.0,
            orientation: 0.0,
            velocity: vec2(0.0, 0.0),
            color: Color::new(rand::gen_range(0.2, 1.0), rand::gen_range(0.2, 1.0), rand::gen_range(0.2, 1.0), 1.0),
        
            boid_radius: 20.0,
            min_distance: 2.0
        });
    }
    return boids;
}

#[macroquad::main("HelloWorld")]
async fn main() {

    const NUMBER_BOIDS: usize = 100;
    let mut boids = prepare_boids(NUMBER_BOIDS);

    loop {
        clear_background(WHITE);
    
        let (mouse_x, mouse_y) = mouse_position();

        for boid in &mut boids {
            let orientation = (mouse_y - boid.position.y).atan2(mouse_x - boid.position.x);
            boid.velocity = vec2(orientation.cos(), orientation.sin()) * 100.0;
            boid.orientation = boid.velocity.y.atan2(boid.velocity.x);
            boid.position += boid.velocity * get_frame_time();
            
            

            boid.draw();
        }

        next_frame().await;
    }
}
