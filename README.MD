# Boids (v0.1)

![Boids 0.1 recording](resources/0.1_recording.gif)

This is a small Rust + Macroquad sandbox where I am building a boids-style simulation.

Current state in `0.1`:
- Spawns 100 triangle agents with random colors and positions.
- Updates each boid every frame.
- Boids currently steer toward the mouse cursor and rotate to match their velocity.
- Includes early helper methods for neighborhood, centroid, and distance-based behavior for future flocking rules.

Run with:

```bash
cargo run
```