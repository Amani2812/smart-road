# Road Intersection (Rust + SDL2)

Traffic, traffic, traffic...

This project implements a traffic control strategy for a 4-way road intersection and visualizes it with a simulation using **Rust** and **SDL2**.

## Objectives

Create a simulation that models:

- Two crossing roads with one lane in each direction
- Traffic lights controlling lane entry into the intersection
- Vehicles with fixed behavior and route assignments
- Dynamic congestion-aware traffic control to keep queues below lane capacity
- Keyboard-driven vehicle spawning

## Environment and Rules

You must create an environment containing all the objects and behaviors below.

### 1) Roads

Create two roads that cross to form an intersection.

- Each road has one lane in each direction.
- Vehicles approaching the intersection may:
  - turn left
  - turn right
  - continue straight

```text
                        North
                    |  ↓  |  ↑  |
                    |  ↓  |  ↑  |
                    |     |     |
                    |     |     |
                    |     |     |
                    |     |     |
     _______________|     |     |_______________
     ← ←                                     ← ←
East ---------------             --------------- West
     → →                                     → →
     _______________             _______________
                    |     |     |
                    |     |     |
                    |     |     |
                    |     |     |
                    |     |     |
                    |  ↓  |  ↑  |
                    |  ↓  |  ↑  |
                        South
```

### 2) Traffic lights

Traffic lights are placed at each lane’s entry point into the intersection.

For this project, traffic lights use only:

- **Red**
- **Green**

Traffic light control must:

- Avoid collisions in the intersection
- Dynamically adapt to congestion

#### Dynamic Congestion Rule

Maximum queue length for each lane:

```text
capacity = floor(lane_length / (vehicle_length + safety_gap))
```

Where:

- `lane_length`: distance from spawn point to stop line
- `vehicle_length`: approximate car length in simulation units
- `safety_gap`: minimum safe distance between vehicles

If lane queue reaches capacity, logic should adapt (for example: extend green phase for that lane direction) to prevent overflow.

### 3) Vehicles

Vehicles must follow these rules:

- Color must represent the selected route (left/right/straight)
- Route is immutable once spawned
- Each vehicle has fixed velocity
- Vehicles maintain safe distance from vehicle ahead
- Vehicles stop at red lights and proceed on green when safe
- No privileged vehicle types (no emergency overrides)

## Controls

Use keyboard input to spawn vehicles:

- `↑` Up: spawn from **south** moving toward intersection
- `↓` Down: spawn from **north** moving toward intersection
- `→` Right: spawn from **west** moving toward intersection
- `←` Left: spawn from **east** moving toward intersection
- `r`: spawn from random direction
- `Esc`: end simulation

Vehicle spawn must be anti-spam and respect safety distance at spawn.

## Build and Run

## Requirements

- Rust (stable)
- SDL2 runtime available on your system

## Commands

```bash
cargo check
cargo run
```

## Current Implementation Summary

- Rust + SDL2 simulation loop
- 4-way intersection rendering
- Intersection layout asset in `assets/intersection_layout.txt`
- Red/green traffic light phases
- Congestion-aware phase extension
- Vehicle route coloring:
  - Left turn: yellow
  - Right turn: cyan
  - Straight: green
- Safety-distance following logic
- Route-aware movement for left, right, and straight paths
- Multiple vehicle speeds with slowdown near unsafe conflicts
- Anti-spam spawning with cooldown and spawn-gap checks
- Keyboard controls as specified
- Exit statistics window with throughput, velocity, timing, close-call, and congestion metrics

## Bonus Ideas

Optional improvements:

- Vehicle sprite animation
- Traffic light animation and sprite assets
- More realistic turning curves and pathing
- Metrics HUD (queue length, wait times, throughput)

Suggested asset sources:

- limezu
- finalbossblue
- spriters-resource

## Reference

- SDL2 Rust docs: https://docs.rs/sdl2/0.34.3/sdl2/
