use bevy::prelude::*;
// use bevy::Camera2dBundle;
fn main() {
    App::new()
    .add_plugins(DefaultPlugins)
    .add_systems(Startup, setup)
    .run();
}
// fn setup(mut commands: Commands, asset_server: Res<AssetServer>, mut texture_atlases: ResMut<Assets<TextureAtlas>>) {
//     commands.spawn(Camera2dBundle::default());
    
// }
fn setup(mut commands: Commands) {
    commands.spawn(Camera2dBundle::default());
}