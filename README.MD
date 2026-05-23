# Boids (v0.1)

![Boids 0.1 recording](resources/0.1_recording.gif)

## Boids (v0.2)

![Boids 0.2 recording](resources/0.2_recording.gif)

This is a small Rust + Macroquad sandbox where I am building a boids-style simulation.

Current state in `0.1`:
- Spawns 100 triangle agents with random colors and positions.
- Updates each boid every frame.
- Boids currently steer toward the mouse cursor and rotate to match their velocity.
- Includes early helper methods for neighborhood, centroid, and distance-based behavior for future flocking rules.

What changed in `0.2`:
- Increased boid count to 5000 for denser flock behavior.
- Added a spatial grid to speed up neighborhood lookups.
- Reused a nearby-boids buffer to reduce per-frame allocations.
- Added separation, alignment, and cohesion steering forces.
- Added a small wandering behavior for director boids.
- Added speed clamp and friction handling for smoother movement.

Run with:

```bash
cargo run
```