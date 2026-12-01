//! This is a really basic example of how to use dogoap with `bevy_dogoap` for use in Bevy
//! It sets up two states on a entity, `is_hungry` and `is_tired`
//! Then it sets up two possible actions:
//! - `SleepAction`, which sets `is_tired` to false
//! - `EatAction`, which requires `is_tired` to be false, and sets `is_hungry` to true
//!
//! We run a bunch of `app.update()` instead of `app.run()`, then print the final state after
//! those updates, so there is some sort of end to it all...
//!
//! Final state should be that `is_hungry` is false, and `is_tired` is false

use bevy::scene::ScenePlugin;
use bevy::{log::LogPlugin, prelude::*};
use bevy_app::ScheduleRunnerPlugin;
use bevy_log::Level;
// bevy_dogoap exposes a `prelude` that contains everything you might need
use bevy_dogoap::prelude::*;

// This is a DatumComponent that can hold one value
#[derive(Component, Clone, Default, DatumComponent)]
struct IsHungry(bool);

#[derive(Component, Clone, Default, DatumComponent)]
struct IsTired(bool);

// This is our ActionComponent that gets added whenever the planner thinks
// the entity needs to perform the action in order to reach the goal
#[derive(Component, Reflect, Clone, Default, ActionComponent)]
struct EatAction;

#[derive(Component, Reflect, Clone, Default, ActionComponent)]
struct SleepAction;

fn startup(mut commands: Commands) {
    // This is the goal we want the planner to help us reach
    let goal = Goal::from_reqs(&[IsHungry::is(false), IsTired::is(false)]);

    // Our first action, the eat action, that sets is_hungry to false
    // but requires is_tired to be set to false first
    let eat_action = EatAction::action()
        .with_precondition(IsTired::is(false))
        .with_mutator(IsHungry::set(false));

    // Our first action, the sleep action, that sets is_tired to false
    // No preconditions in order to sleep
    let sleep_action = SleepAction::action().with_mutator(IsTired::set(false));

    // Create the planner that
    // - registers our actions
    // - initializes the state
    // - registers our goal(s)
    let npc = commands
        .spawn_scene(bsn! {
            Name::new("NPC")
            Planner::new({vec![goal]})
            ActionRef::<EatAction>::new(eat_action)
            ActionRef::<SleepAction>::new(sleep_action)
            IsHungry(true)
            IsTired(true)
        })
        .id();

    commands.entity(npc).trigger(UpdatePlan::from);
}

// These two systems are regular Bevy systems. Looks for Entities that have
// both EatAction and IsHungry, and when it finds one, replace the IsHungry
// component with one that says `false`
fn handle_eat_action(
    mut commands: Commands,
    mut query: Query<(Entity, &mut IsHungry), With<EatAction>>,
) {
    for (entity, mut need) in query.iter_mut() {
        *need = IsHungry(false);
        commands.entity(entity).remove::<EatAction>();
        info!("IsHungry been set to false and removed EatAction");
    }
}

// Same goes for the sleep_action, but with SleepAction and IsTired
fn handle_sleep_action(
    mut commands: Commands,
    mut query: Query<(Entity, &mut IsTired), With<SleepAction>>,
) {
    for (entity, mut need) in query.iter_mut() {
        *need = IsTired(false);
        commands.entity(entity).remove::<SleepAction>();
        info!("IsTired been set to false and removed SleepAction");
    }
}

fn print_result(mut app_exit: MessageWriter<AppExit>, s_planner: Single<&Planner>) {
    if s_planner.current_plan.is_some() {
        return;
    }

    info!("Final state in our planner:");
    info!("{:#?}", s_planner.state);
    app_exit.write(AppExit::Success);
}

fn main() {
    let mut app = App::new();
    // We need to register our components as DatumComponent, otherwise planner won't be able to find them
    register_components!(app, [IsHungry, IsTired]);
    register_actions!(app, [EatAction, SleepAction]);

    app.add_plugins((MinimalPlugins, AssetPlugin::default(), ScenePlugin));

    // Make sure to include the DogoapPlugin which manages the planner for us
    app.add_plugins(DogoapPlugin::default());

    // We configure the logplugin to output debug info for both dogoap and bevy_dogoap
    app.add_plugins(LogPlugin {
        filter: "dogoap=debug,bevy_dogoap=debug".to_string(),
        level: Level::DEBUG,
        ..default()
    });

    app.add_systems(Startup, startup);
    app.add_systems(
        FixedUpdate,
        (handle_eat_action, handle_sleep_action, print_result),
    );
    app.run();
}
