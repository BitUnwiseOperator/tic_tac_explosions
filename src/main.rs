use bevy::prelude::*;

fn main() {
    let mut app = App::new();
    app.add_plugins((DefaultPlugins,))
        .add_systems(Startup, setup);
    app.run();
}
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);

    let gridline = meshes.add(Rectangle::new(500.0, 50.0));
    let color = materials.add(Color::hsl(360_f32, 0.95, 0.7));

    for y in [-100.0, 100.0] {
        commands.spawn((
            Mesh2d(gridline.clone()),
            MeshMaterial2d(color.clone()),
            Transform::from_xyz(0.0, y, 0.0),
        ));
    }
    for x in [-100.0, 100.0] {
        commands.spawn((
            Mesh2d(gridline.clone()),
            MeshMaterial2d(color.clone()),
            Transform::from_xyz(x, 0.0, 0.0)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        ));
    }
    // create grabbable x and o shape.
}
