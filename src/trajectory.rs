use bevy::{prelude::*, color::palettes::css::*};

use crate::{GameState, sling::Sling};

#[derive(Default, Reflect, GizmoConfigGroup)]
struct MyRoundGizmos {}

pub fn plugin(app: &mut App) {
    app.init_gizmo_group::<MyRoundGizmos>()
       .add_systems(Update, draw_trajectory.run_if(in_state(GameState::Playing)));
}

fn draw_trajectory(
    mut gizmos: Gizmos,
    mut my_gizmos: Gizmos<MyRoundGizmos>,
    sling: Res<Sling>,
    time: Res<Time>,
) {
    gizmos.arrow_2d(
        sling.pos,
        sling.velocity * 0.5,
        YELLOW,
    );
}
