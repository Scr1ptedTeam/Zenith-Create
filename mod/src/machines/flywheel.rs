//! The Flywheel in the game (`FlywheelBlock`, `FlywheelBlockEntity`, `FlywheelRenderer`): a brass
//! wheel on a shaft axis that turns with the network and, being heavy, takes a while to speed up
//! and slow down. It has no stress impact (`CStress.setNoImpact`).
//!
//! Client-side interpolation follows FlywheelBlockEntity and FlywheelRenderer.
use crate::compat::{
    BlockEntityEvent, BlockEntityRenderBoundingBoxEvent, BlockEntitySubmitEvent,
    BlockEntityTickEvent, BlockEntityTicksEvent, BlockEntityUpdateTagEvent, BlockStateId, Compound,
    Flow, Hooks, Host, LevelHost, PlaceBlockEvent, StandaloneModelsEvent, StateForPlacementEvent,
    UseItemOnEvent,
};
use create_kinetics::neoforge::FlywheelMotion;
use create_kinetics::{Axis, Dir, Kind, Node};

use super::encased;
use crate::{kinetic, util};

pub const ID: &str = "create:flywheel";
/// `AllPartialModels`-style: the wheel without its shaft, Create's `.obj`.
const WHEEL_MODEL: &str = "create:block/flywheel/block";

const CENTRE: [f32; 3] = [0.5; 3];

struct Flywheel;

pub fn hooks() -> Box<dyn Hooks> {
    Box::new(Flywheel)
}

#[derive(Default)]
struct Visual {
    motion: FlywheelMotion,
    tick: i64,
    rpm: f32,
}
type Wheels = std::collections::HashMap<[i32; 3], Visual>;
static WHEELS: std::sync::Mutex<Option<Wheels>> = std::sync::Mutex::new(None);

fn frame(pos: [i32; 3], now: i64, rpm: f32, partial: f32) -> (f32, bool) {
    let mut guard = WHEELS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let wheels = guard.get_or_insert_with(Wheels::new);
    if wheels.len() >= 4096 && !wheels.contains_key(&pos) {
        wheels.retain(|_, v| v.tick == now || v.tick == now - 1);
        if wheels.len() >= 4096 {
            if let Some(key) = wheels.keys().next().copied() {
                wheels.remove(&key);
            }
        }
    }
    let v = wheels.entry(pos).or_insert_with(|| Visual {
        tick: now,
        rpm,
        ..Default::default()
    });
    let elapsed = now.saturating_sub(v.tick);
    // Initial observation, world time reset or unseen for > 60s: new client block entity.
    if !(0..=1200).contains(&elapsed) {
        v.motion = FlywheelMotion::default();
    } else {
        for _ in 1..elapsed {
            v.motion.tick(v.rpm);
        }
        if elapsed > 0 {
            v.motion.tick(rpm);
        }
    }
    v.tick = now;
    v.rpm = rpm;
    (v.motion.angle(partial), rpm == 0. && v.motion.stopped())
}

impl Hooks for Flywheel {
    fn standalone_models(&self, event: &mut StandaloneModelsEvent<'_>) {
        event.models.push(WHEEL_MODEL.to_owned());
    }

    fn block_entity(
        &self,
        _: &mut dyn Host,
        event: &mut BlockEntityEvent<'_>,
    ) -> Option<(String, Compound)> {
        (event.block == ID).then(|| (ID.to_owned(), kinetic::new_entity()))
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == ID {
            event.ticks = true;
        }
    }

    /// `FlywheelBlockEntity.createRenderBoundingBox`: inflated by 2 blocks.
    fn block_entity_render_bounding_box(
        &self,
        _: &dyn Host,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        if event.block == ID {
            *event.bounds = [-2.0, -2.0, -2.0, 3.0, 3.0, 3.0];
        }
    }

    fn block_entity_tick(&self, host: &mut dyn Host, event: &mut BlockEntityTickEvent<'_>) {
        if event.entity.id != ID {
            return;
        }
        let pos = event.pos;
        let Some(axis) = host
            .block_property(pos, "axis")
            .as_deref()
            .and_then(Axis::from_name)
        else {
            return;
        };
        // `CStress.setNoImpact`: a shaft with a wheel on it.
        let Some((_, changed)) =
            kinetic::tick(host, pos, event.entity, Node::passive(Kind::Shaft(axis)))
        else {
            return;
        };
        if changed {
            host.block_entity_sync(pos);
        }
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        if event.entity.id != ID {
            return None;
        }
        Some(kinetic::update_tag(event.entity))
    }

    /// `FlywheelRenderer`: the shaft at the network's speed, and the wheel at its own.
    fn block_entity_submit(&self, host: &dyn Host, event: &mut BlockEntitySubmitEvent<'_>) {
        if event.block != ID {
            return;
        }
        let Some(axis) = host
            .block_state_property(event.state, "axis")
            .and_then(Axis::from_name)
        else {
            return;
        };
        let rpm = kinetic::speed(event.entity);
        encased::draw_shaft(host, &mut *event.draw, axis, event.pos, rpm);

        let draw = &mut *event.draw;
        let (angle, settled) = frame(event.pos, draw.game_time, rpm, draw.partial);
        draw.rotate_about(axis.unit(), angle, CENTRE);
        draw.push();
        // The model is drawn for the y axis; the blockstate turns it for the others
        // (`blockstates/flywheel.json`: x is x 90 y 90, z is x 90 y 180).
        let (x, y) = match axis {
            Axis::Y => (0.0, 0.0),
            Axis::X => (90.0, 90.0),
            Axis::Z => (90.0, 180.0),
        };
        if y != 0.0 {
            draw.rotate_about(Axis::Y.unit(), -y, CENTRE);
        }
        if x != 0.0 {
            draw.rotate_about(Axis::X.unit(), -x, CENTRE);
        }
        host.draw_model(draw, WHEEL_MODEL, 0xFF_FFFF);
        draw.pop();
        if settled {
            draw.still();
            draw.keep();
        }
    }

    /// `RotatedPillarKineticBlock.getStateForPlacement`: along the axis the player looks.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockStateId>> {
        encased::placement_state(level, event, &[ID])
    }

    fn place_block(&self, host: &mut dyn Host, event: &mut PlaceBlockEvent<'_>) {
        encased::align_axis(host, event, &[ID]);
    }

    fn use_item_on(&self, host: &mut dyn Host, event: &mut UseItemOnEvent<'_>) -> Flow {
        if &*event.stack.item != util::WRENCH || host.block(event.pos) != ID {
            return Flow::Continue;
        }
        let Some(face) = Dir::from_normal(event.face) else {
            return Flow::Continue;
        };
        if host
            .acting_player()
            .is_some_and(|player| !util::first_click(host, player.uuid, event.pos))
        {
            return Flow::Cancel;
        }
        // `IWrenchable`: sneaking picks it up, otherwise a quarter turn about the face's axis.
        util::wrench(host, event.pos, |host| {
            encased::rotate_block(host, event.pos, face);
        })
    }
}
