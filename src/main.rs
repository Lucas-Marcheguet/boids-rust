use macroquad::prelude::*;

trait Drawable {
    fn draw(&self);
}

struct SpatialGrid {
    cell_size: f32,
    cols: usize,
    rows: usize,
    cells: Vec<Vec<Boid>>, // taille fixe cols*rows
}

impl SpatialGrid {
    fn new(cell_size: f32, screen_width: f32, screen_height: f32) -> Self {
        let cols = (screen_width / cell_size).ceil() as usize;
        let rows = (screen_height / cell_size).ceil() as usize;
        let cells = vec![Vec::new(); cols * rows];
        SpatialGrid { cell_size, cols, rows, cells }
    }

    fn rebuild(&mut self, boids: &[Boid]) {
        self.cells.iter_mut().for_each(|cell| cell.clear());
        for &boid in boids {
            
            let cell_x = (boid.position.x / self.cell_size) as usize;
            let cell_y = (boid.position.y / self.cell_size) as usize;
            let index = (cell_y * self.cols + cell_x) % self.cells.len();
            self.cells[index].push(boid);
        }
    }

    fn get_neighbors(&self, position: Vec2, radius: f32, out: &mut Vec<Boid>) {
        out.clear(); // remet len à 0, garde la mémoire allouée
        let radius_sq = radius * radius;
        let cx = (position.x / self.cell_size) as i32;
        let cy = (position.y / self.cell_size) as i32;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let nx = cx + dx;
                let ny = cy + dy;
                if nx >= 0 && nx < self.cols as i32 && ny >= 0 && ny < self.rows as i32 {
                    let index = ny as usize * self.cols + nx as usize;
                    for &boid in &self.cells[index] {
                        if (boid.position - position).length_squared() < radius_sq {
                            out.push(boid);
                        }
                    }
                }
            }
        }
    }
}

#[derive(Copy, Clone)]
struct Boid {
    id: usize,
    position: Vec2, // Center of triangle
    orientation: f32, // Angle in radians
    velocity: Vec2,
    width: f32,
    height: f32,
    color: Color,
    friction: f32,
    boid_radius: f32,
    min_distance: f32,
    is_director: bool,
    wander_angle: f32,
    cell_x: i32,
    cell_y: i32,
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
    
    fn get_nearby_boids(&self, boids: &[Boid]) -> Vec<Boid> {
        let mut res: Vec<Boid> = Vec::new();
        for elem_boid in boids{
            if self.point_inside_surface(elem_boid.position, self.position, self.boid_radius) {
                res.push(*elem_boid);
            };
        }
        return res;
    }

    fn get_centroid(&self, nearby_boids: &[Boid]) -> Vec2 {
        let mut total_x = 0.0;
        let mut total_y = 0.0;
        let neighbors = nearby_boids;
        let neighbors_len = neighbors.len() as f32;
        if neighbors_len == 0.0 {
            return self.position;
        }
        for boid in neighbors {
            total_x += boid.position.x;
            total_y += boid.position.y;
        }
        return vec2(total_x/neighbors_len, total_y/neighbors_len);
    }

    fn separation(&self, nearby_boids: &[Boid]) -> Vec2 {
        let mut steer = vec2(0.0, 0.0);
        for boid in nearby_boids {
            let offset = self.position - boid.position;
            let dist = offset.length();
            if dist > 0.0 && dist < self.min_distance {
                let strength = self.min_distance - dist;
                steer += offset.normalize() * strength;
            }
        }
        steer
    }

    fn cohesion(&self, nearby_boids: &[Boid]) -> Vec2 {
        let centroid = self.get_centroid(nearby_boids);
        return centroid - self.position;
    }

    fn alignment(&self, nearby_boids: &[Boid]) -> Vec2 {
        let mut sum = vec2(0.0, 0.0);
        for boid in nearby_boids {
            sum += vec2(boid.orientation.cos(), boid.orientation.sin());
        }
        sum.normalize_or_zero()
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
            id: rand::gen_range(0, usize::MAX),
            position: vec2(rand::gen_range(0.0, screen_width()), rand::gen_range(0.0, screen_height())),
            width: 5.0,
            height: 5.0,
            orientation: 0.0,
            velocity: vec2(0.0, 0.0),
            color: Color::new(rand::gen_range(0.2, 1.0), rand::gen_range(0.2, 1.0), rand::gen_range(0.2, 1.0), 1.0),
            friction: 0.0,
            boid_radius: 20.0,
            min_distance: 17.0,
            is_director: rand::gen_range(0.0, 1.0) < 0.05,
            wander_angle: rand::gen_range(0.0, std::f32::consts::TAU),
            cell_x: 0,
            cell_y: 0,
        });
    }
    return boids;
}

#[macroquad::main("Boids")]
async fn main() {

    const NUMBER_BOIDS: usize = 5000;
    let mut boids = prepare_boids(NUMBER_BOIDS);
    let mut spatial_grid = SpatialGrid::new(1.0, screen_width(), screen_height());
    let mut nearby_boids_buffer = Vec::new(); // buffer réutilisé pour éviter les allocations
    loop {
        clear_background(WHITE);
    
        let (mouse_x, mouse_y) = mouse_position();
        let snapshot = boids.clone();
        spatial_grid.rebuild(&snapshot);
        for boid in &mut boids {
            // let nearby_boids = boid.get_nearby_boids(&snapshot);
            
            spatial_grid.get_neighbors(boid.position, boid.boid_radius, &mut nearby_boids_buffer);
            let seek_cursor = boid.velocity_to_point(vec2(mouse_x, mouse_y));
            let separation = boid.separation(&nearby_boids_buffer);
            let alignment = boid.alignment(&nearby_boids_buffer);
            let cohesion = boid.cohesion(&nearby_boids_buffer);
            let mut acceleration = separation * 20.0 + cohesion * 100.0 + alignment * 150.0 + seek_cursor * 10.0;
            
            if boid.is_director {
                boid.wander_angle += rand::gen_range(-0.05, 0.05);
                acceleration += vec2(boid.wander_angle.cos(), boid.wander_angle.sin()) * 50.0;
            }

            boid.velocity += acceleration * get_frame_time();
            boid.velocity *= 1.0 - boid.friction;                          // friction : dissipe l'oscillation
            boid.velocity = boid.velocity.clamp_length_max(500.0); // vitesse max
            boid.position += boid.velocity * get_frame_time();
            boid.orientation = boid.velocity.y.atan2(boid.velocity.x);
            
            boid.draw();
            nearby_boids_buffer.clear(); // réinitialise le buffer pour le prochain boid
        }

        next_frame().await;
    }
}
