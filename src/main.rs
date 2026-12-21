#![deny(clippy::all)]
#![forbid(unsafe_code)]

use error_iter::ErrorIter as _;
use log::error;
use pixels::{Error, Pixels, SurfaceTexture};
use rand::RngExt;
use std::io::{self, Write};
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::dpi::LogicalSize;
use winit::event::{Event, WindowEvent};
use winit::event_loop::EventLoop;
use winit::keyboard::KeyCode;
use winit::window::Window;
use winit_input_helper::WinitInputHelper;

mod grid;
use grid::Grid;
mod life;
use life::{collide, pair_mut, Life};
mod species;
use species::Species;
mod prey_bacteria;
use prey_bacteria::Prey_Bacteria;
mod pred_bacteria;
use pred_bacteria::Pred_Bacteria;
mod world;
use world::World;
mod body;
use body::Body;

/// How much simulated time one physics step covers (60 steps per second).
const PHYSICS_DT: Duration = Duration::from_micros(16_667);
/// Most real time we'll try to catch up on in one frame. Stops a long stall
/// (e.g. dragging the window) from triggering hundreds of physics steps at once.
const MAX_FRAME_TIME: Duration = Duration::from_millis(250);
/// Representation of the application state. In this example, a box will bounce around the screen.
const NUM_LifeS: u64 = 5000;
const Life_SIZE: i16 = 5;
/// Grid cell size. Must be at least the largest interaction distance, which
/// for box collisions is the largest Life size. Bigger = more checks.

fn main() -> Result<(), Error> {
    let mut rng = rand::rng();

    let world = World::new();

    // spawning random Lifes
    let mut lifes: Vec<Life> = Vec::with_capacity(NUM_LifeS as usize);
    let size = Life_SIZE;
    let max_x = world.window_width.saturating_sub(1) as f64;
    let max_y = world.window_height.saturating_sub(1) as f64;

    for _ in 0..NUM_LifeS {
        let p = Life {
            body: Body {
                size,
                x: rng.random_range(0.0..=max_x),
                y: rng.random_range(0.0..=max_y),
                vel_x: rng.random_range(-50.0..=50.0),
                vel_y: rng.random_range(-50.0..=50.0),
                // vel_x: 0.0,
                // vel_y: 0.0,
                bounciness: 1.0,
                max_velocity: 1000.0,
                mass: 100.0,
                color: [0x00, 0x44, 0x00, 0xff],
                tick: 0,
                health: 1,
            },
            species: Species::Prey_Bacteria(Prey_Bacteria {}),
        };
        lifes.push(p);
    }

    let p = Life {
        body: Body {
            size,
            x: rng.random_range(0.0..=max_x),
            y: rng.random_range(0.0..=max_y),
            vel_x: rng.random_range(-50.0..=50.0),
            vel_y: rng.random_range(-50.0..=50.0),
            // vel_x: 0.0,
            // vel_y: 0.0,
            bounciness: 1.0,
            max_velocity: 1000.0,
            mass: 100.0,
            color: [0x44, 0x00, 0x00, 0xff],
            tick: 0,
            health: 1,
        },
        species: Species::Pred_Bacteria(Pred_Bacteria {
            food: 10,
            reproduce: false,
        }),
    };
    lifes.push(p);

    println!("Lifes Spawned: {}", lifes.len());

    let max_val: i16 = lifes.iter().map(|item| item.body.size).fold(0, i16::max);
    let mut grid = Grid::new(max_val as f64, world.window_width, world.window_height);

    env_logger::init();
    let event_loop = EventLoop::new().unwrap();
    let mut input = WinitInputHelper::new();
    let window = {
        let size = LogicalSize::new(world.window_width as f64, world.window_height as f64);
        #[allow(deprecated)]
        Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title("Hello Pixels")
                        .with_inner_size(size)
                        .with_min_inner_size(size),
                )
                .unwrap(),
        )
    };

    let mut pixels = {
        let window_size = window.inner_size();
        let surface_texture = SurfaceTexture::new(window_size.width, window_size.height, &window);
        Pixels::new(
            world.window_width as u32,
            world.window_height as u32,
            surface_texture,
        )?
    };

    // Fixed-timestep bookkeeping: real time that has passed but hasn't been simulated yet.
    let mut last_frame = Instant::now();
    let mut accumulator = Duration::ZERO;
    let mut prev_mouse_x = 0.0;
    let mut prev_mouse_y = 0.0;

    #[allow(deprecated)]
    let res = event_loop.run(|event, elwt| {
        match event {
            Event::Resumed => {}
            Event::NewEvents(_) => input.step(),
            Event::AboutToWait => input.end_step(),
            Event::DeviceEvent { event, .. } => {
                input.process_device_event(&event);
            }
            Event::WindowEvent { event, .. } => {
                if input.process_window_event(&event) {
                    // Close events
                    if input.key_pressed(KeyCode::Escape) || input.close_requested() {
                        elwt.exit();
                        return;
                    }
                }

                // Draw the current frame
                if event == WindowEvent::RedrawRequested {
                    // Add the real time since the last frame to the accumulator
                    let now = Instant::now();
                    accumulator += (now - last_frame).min(MAX_FRAME_TIME);
                    last_frame = now;

                    let mut world_physics_time = Duration::ZERO;
                    let mut Life_physics_time = Duration::ZERO;
                    let mut mouse_physics_time = Duration::ZERO;
                    // let mut physics_steps = 0u32;

                    while accumulator >= PHYSICS_DT {
                        let dt = PHYSICS_DT.as_secs_f64();

                        let start = Instant::now();
                        grid.rebuild(&mut lifes);
                        grid.for_each_pair(|i, j| {
                            let (a, b) = pair_mut(&mut lifes, i, j);
                            collide(a, b);
                        });
                        Life_physics_time += start.elapsed();

                        let start = Instant::now();
                        let mut newborns = Vec::new();

                        for p in &mut lifes {
                            p.update(dt, world.gravity, world.window_width, world.window_height);

                            match &mut p.species {
                                Species::Pred_Bacteria(pred) => {
                                    if pred.reproduce {
                                        pred.reproduce = false;
                                        newborns.push(Life {
                                            body: Body {
                                                size,
                                                x: p.body.x
                                                    + rng.random_range(
                                                        (p.body.size as f64)
                                                            ..=(p.body.size as f64 + 10.0),
                                                    ) * if rng.random_bool(0.5) {
                                                        1.0
                                                    } else {
                                                        -1.0
                                                    },
                                                y: p.body.y
                                                    + rng.random_range(
                                                        (p.body.size as f64)
                                                            ..=(p.body.size as f64 + 10.0),
                                                    ) * if rng.random_bool(0.5) {
                                                        1.0
                                                    } else {
                                                        -1.0
                                                    },
                                                vel_x: -p.body.vel_x,
                                                vel_y: -p.body.vel_x,
                                                bounciness: 1.0,
                                                max_velocity: 1000.0,
                                                mass: 100.0,
                                                color: [0x44, 0x00, 0x00, 0xff],
                                                tick: 0,
                                                health: 1,
                                            },
                                            species: Species::Pred_Bacteria(Pred_Bacteria {
                                                food: 10,
                                                reproduce: false,
                                            }),
                                        });
                                    }
                                }
                                Species::Prey_Bacteria(_) => {}
                            }
                        }

                        lifes.extend(newborns);

                        world_physics_time += start.elapsed();

                        lifes.retain(|entity| entity.body.health > 0);

                        accumulator -= PHYSICS_DT;
                    }

                    let start_draw_time = Instant::now();
                    world.draw(pixels.frame_mut(), &lifes);
                    let draw_duration = start_draw_time.elapsed();

                    let mut out = io::stdout().lock();
                    write!(
                        out,
                        "\r\x1b[  Life: {} | World: {:.2}ms | P2P: {:.2}ms | \
                        Draw: {:.2}ms ]",
                        lifes.len(),
                        world_physics_time.as_secs_f64() * 1000.0,
                        Life_physics_time.as_secs_f64() * 1000.0,
                        draw_duration.as_secs_f64() * 1000.0,
                    )
                    .ok();
                    let _ = out.flush();

                    if let Err(err) = pixels.render() {
                        log_error("pixels.render", err);
                        elwt.exit();
                        return;
                    }

                    // Ask for the next frame
                    window.request_redraw();
                }
            }
            _ => {}
        }
    });
    res.map_err(|e| Error::UserDefined(Box::new(e)))
}

fn log_error<E: std::error::Error + 'static>(method_name: &str, err: E) {
    error!("{method_name}() failed: {err}");
    for source in err.sources().skip(1) {
        error!("  Caused by: {source}");
    }
}
