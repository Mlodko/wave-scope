use std::time::Duration;

use usvg::{Node, Path, Tree, tiny_skia_path::Point};

use crate::wav::{normalize_stereo, write_stereo_wav};

mod epicycle;
mod wav;

fn main() {
    let input_bytes = include_bytes!("../signalis.svg");
    let tree = Tree::from_data(input_bytes, &usvg::Options::default()).unwrap();
    let points = match extract_polylines(tree.root().children()) {
        Ok(points) => points,
        Err(e) => {
            eprintln!("Error while extracting points: {}", e);
            return;
        }
    };
    for point in &points {
        println!("({}, {})", point.x, point.y);
    }
    
    let k_components = 1024;
    let sample_rate_hz: u32 = 44100;
    let wav_length = Duration::from_secs(30);
    let target_drawing_freq_hz: f32 = 330.0;
    
    let loops: u32 = (target_drawing_freq_hz * wav_length.as_secs() as f32).round() as u32;
    let sample_count = sample_rate_hz * wav_length.as_secs() as u32;
    
    let (mut signal_l, mut signal_r) = epicycle::generate_epicycle_signal(&points, k_components, sample_count as usize, loops);

    let target_max_amplitude: f32 = 0.9;
    
    normalize_stereo(&mut signal_l, &mut signal_r, target_max_amplitude);
    
    let out_path = std::path::Path::new("./output.wav");
    if let Err(e) = write_stereo_wav(out_path, sample_rate_hz, &signal_l, &signal_r) {
        eprintln!("Error while writing wav file: {}", e);
        return;
    }
    let absolute_path = std::fs::canonicalize(out_path).unwrap();
    println!("Successfully written wav file to {}", absolute_path.display());
}

fn extract_polylines(nodes: &[Node]) -> anyhow::Result<Vec<Point>> {
    let mut points = Vec::new();
    for node in nodes {
        match node {
            Node::Path(path) => process_path(path, &mut points),
            Node::Group(group) => {
                let mut group_points = extract_polylines(group.children())?;
                points.append(&mut group_points);
            },
            _ => {}
        }
    }
    Ok(points)
}

fn process_path(path: &Path, points: &mut Vec<Point>) {
    let path = path.data();
    points.extend(path.points());
}