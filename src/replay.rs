//! Versioned, fixed-index recordings of immutable expansion snapshots.
//! The model uses the same gauge and analytic evolution as research::Evolution.

use crate::{C, G, Run, research::Evolution};
use serde::{Deserialize, Serialize};
use std::{
    f64::consts::PI,
    fs::File,
    io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    path::Path,
    time::Instant,
};

const MAGIC: &[u8; 8] = b"THORNE\0\x01";
const HEADER_LIMIT: u32 = 64 * 1024;
const FRAME_SIZE: u64 = 7 * 8;
pub const TIME_CONVENTION: &str = "Cosmic coordinate time t [s] (proper time for comoving dust)";
pub const ASSUMPTIONS: &str = "Spherical homogeneous expansion of an ultrastatic Ellis spatial slice, with a massless ghost scalar, comoving pressureless dust, and Λ = 0. No nonlinear collapse or spatially varying backreaction.";
const MODEL: &str = "ellis-scalar-dust/v1";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snapshot {
    pub time: f64,
    pub scale: f64,
    pub throat: f64,
    pub hubble: f64,
    pub ghost_density: f64,
    pub dust_density: f64,
    pub friedmann_residual: f64,
}

impl Snapshot {
    fn values(self) -> [f64; 7] {
        [
            self.time,
            self.scale,
            self.throat,
            self.hubble,
            self.ghost_density,
            self.dust_density,
            self.friedmann_residual,
        ]
    }

    fn read(reader: &mut impl Read) -> io::Result<Self> {
        let mut values = [0.0; 7];
        for value in &mut values {
            let mut bytes = [0; 8];
            reader.read_exact(&mut bytes)?;
            *value = f64::from_le_bytes(bytes);
        }
        let [
            time,
            scale,
            throat,
            hubble,
            ghost_density,
            dust_density,
            friedmann_residual,
        ] = values;
        if !values.iter().all(|n| n.is_finite())
            || time < 0.0
            || scale < 1.0
            || throat <= 0.0
            || hubble < 0.0
            || ghost_density >= 0.0
            || dust_density < 0.0
            || friedmann_residual < 0.0
        {
            return Err(invalid("invalid recorded expansion snapshot"));
        }
        Ok(Self {
            time,
            scale,
            throat,
            hubble,
            ghost_density,
            dust_density,
            friedmann_residual,
        })
    }

    /// Evaluate the spatial fields at x = l_comoving/r₀ on this synchronous slice.
    pub fn spatial(self, x: f64) -> Spatial {
        let inv_r = 1.0 / x.hypot(1.0);
        let shape = inv_r.powi(4);
        let ghost = self.ghost_density * shape;
        Spatial {
            radius: self.throat / inv_r,
            embedding_height: self.throat * x.asinh(),
            spatial_ricci: -2.0 * shape / self.throat.powi(2),
            density: ghost + self.dust_density,
            radial_pressure: ghost,
            transverse_pressure: -ghost,
            // Dimensionless scalar; additive constant chosen to vanish at the throat.
            scalar: x.atan(),
        }
    }
}

/// Visual reconstruction within one compatible analytical expansion interval.
/// Call only on consecutive validated frames from the same recording.
pub fn interpolate(a: Snapshot, b: Snapshot, fraction: f64) -> Result<Snapshot, String> {
    if !(0.0..=1.0).contains(&fraction)
        || b.time <= a.time
        || b.scale < a.scale
        || ![
            (a.throat / a.scale, b.throat / b.scale),
            (a.hubble * a.scale.powf(1.5), b.hubble * b.scale.powf(1.5)),
            (
                a.ghost_density * a.scale.powi(2),
                b.ghost_density * b.scale.powi(2),
            ),
            (
                a.dust_density * a.scale.powi(3),
                b.dust_density * b.scale.powi(3),
            ),
        ]
        .iter()
        .all(|&(left, right)| approximately(left, right))
    {
        return Err("Interpolation requires consecutive compatible expansion slices.".into());
    }
    if fraction == 0.0 {
        return Ok(a);
    }
    if fraction == 1.0 {
        return Ok(b);
    }
    let left = a.scale.powf(1.5);
    let right = b.scale.powf(1.5);
    let volume_root = left + fraction * (right - left);
    let scale = volume_root.powf(2.0 / 3.0);
    let ratio = scale / a.scale;
    let hubble = a.hubble * left / volume_root;
    let dust_density = a.dust_density / ratio.powi(3);
    Ok(Snapshot {
        time: a.time + fraction * (b.time - a.time),
        scale,
        throat: a.throat * ratio,
        hubble,
        dust_density,
        ghost_density: a.ghost_density / ratio.powi(2),
        friedmann_residual: (3.0 * hubble.powi(2) - (8.0 * PI * G / C.powi(2)) * dust_density)
            .abs(),
    })
}

pub struct Spatial {
    pub radius: f64,
    pub embedding_height: f64,
    pub spatial_ricci: f64,
    pub density: f64,
    pub radial_pressure: f64,
    pub transverse_pressure: f64,
    pub scalar: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Metadata {
    pub model: String,
    pub software_version: String,
    pub base_git_revision: Option<String>,
    pub time_convention: String,
    pub assumptions: String,
    pub coordinates: String,
    pub units: String,
    pub method: String,
    pub validation: String,
    pub error_estimate: String,
    pub radius_m: f64,
    pub extent_in_throat_radii: f64,
    pub initial_hubble_per_s: f64,
    pub duration_s: f64,
    pub max_residual_per_s2: f64,
    pub generation_wall_seconds: f64,
    pub samples: u64,
    pub events: Vec<Event>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub frame: u64,
    pub time: f64,
    pub label: String,
}

pub fn generate(run: &Run, evolution: Evolution) -> Result<(Metadata, Vec<Snapshot>), String> {
    let started = Instant::now();
    let frames: Vec<_> = evolution
        .solve(run)?
        .into_iter()
        .map(|e| Snapshot {
            time: e.time,
            scale: e.scale,
            throat: e.radius,
            hubble: e.hubble,
            ghost_density: e.ghost_density,
            dust_density: e.dust_density,
            friedmann_residual: (3.0 * e.hubble.powi(2)
                - (8.0 * PI * G / C.powi(2)) * e.dust_density)
                .abs(),
        })
        .collect();
    let last = frames.len() as u64 - 1;
    let metadata = Metadata {
        model: MODEL.into(), software_version: env!("CARGO_PKG_VERSION").into(),
        base_git_revision: option_env!("THORNE_REVISION").map(str::to_owned),
        time_convention: TIME_CONVENTION.into(), assumptions: ASSUMPTIONS.into(),
        coordinates: "Synchronous cosmic time and comoving x=l₀/r₀, with physical radial distance A(t)r₀x. Embedding coordinates depict the spatial equatorial slice.".into(),
        units: "SI: s, dimensionless A, m, s⁻¹, J/m³, J/m³, s⁻². Pressures use Pa. Scalar is normalized atan(x).".into(),
        method: "Closed-form A=(1+3H₀t/2)^(2/3); uniform output sampling; exact spatial reconstruction. Optional visualization reconstructs between validated consecutive frames with A^(3/2) linear in t.".into(),
        validation: "Friedmann algebraic residual in s⁻². A³ρ_dust is conserved analytically.".into(),
        error_estimate: "No integration truncation error for the closed form. Floating-point residual reported; no certified total error bound.".into(),
        radius_m: run.config.radius, extent_in_throat_radii: run.config.extent, initial_hubble_per_s: evolution.hubble,
        duration_s: evolution.duration, max_residual_per_s2: frames.iter().map(|f| f.friedmann_residual).fold(0.0, f64::max),
        generation_wall_seconds: started.elapsed().as_secs_f64(), samples: last + 1,
        events: vec![
            Event { frame: 0, time: 0.0, label: "Initial slice".into() },
            Event { frame: last, time: frames[last as usize].time, label: "Requested evolution interval completed".into() },
        ],
    };
    Ok((metadata, frames))
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

/// Writes full-precision IEEE-754 records with an explicitly versioned JSON header.
pub fn save(path: &Path, metadata: &Metadata, frames: &[Snapshot]) -> io::Result<()> {
    save_iter(path, metadata, frames.iter().copied())
}

/// Accepts a streaming frame source and writes bounded memory regardless of sample count.
pub fn save_iter(
    path: &Path,
    metadata: &Metadata,
    frames: impl IntoIterator<Item = Snapshot>,
) -> io::Result<()> {
    let header = recording_header(metadata)?;
    let mut out = BufWriter::new(File::create_new(path)?);
    write_recording(&mut out, &header, metadata.samples, frames)?;
    out.flush()
}

pub fn save_numbered(path: &Path, metadata: &Metadata, frames: &[Snapshot]) -> io::Result<std::path::PathBuf> {
    let header = recording_header(metadata)?;
    crate::output_path::write_numbered(path, |out| {
        write_recording(out, &header, metadata.samples, frames.iter().copied())
    })
}

fn recording_header(metadata: &Metadata) -> io::Result<Vec<u8>> {
    let header = serde_json::to_vec(metadata)?;
    if header.len() > HEADER_LIMIT as usize {
        return Err(invalid("recording header is too large"));
    }
    Ok(header)
}

fn write_recording(
    mut out: impl Write,
    header: &[u8],
    samples: u64,
    frames: impl IntoIterator<Item = Snapshot>,
) -> io::Result<()> {
    let mut frames = frames.into_iter();
    out.write_all(MAGIC)?;
    out.write_all(&(header.len() as u32).to_le_bytes())?;
    out.write_all(header)?;
    for _ in 0..samples {
        let frame = frames
            .next()
            .ok_or_else(|| invalid("snapshot count differs from metadata"))?;
        for value in frame.values() {
            out.write_all(&value.to_le_bytes())?;
        }
    }
    if frames.next().is_some() {
        return Err(invalid("snapshot count differs from metadata"));
    }
    Ok(())
}

pub struct Recording {
    file: BufReader<File>,
    metadata: Metadata,
    data_offset: u64,
}

impl Recording {
    pub fn open(path: &Path) -> io::Result<Self> {
        let mut file = BufReader::new(File::open(path)?);
        let mut magic = [0; 8];
        file.read_exact(&mut magic)?;
        if &magic != MAGIC {
            return Err(invalid("unsupported Thorne recording version"));
        }
        let mut length = [0; 4];
        file.read_exact(&mut length)?;
        let length = u32::from_le_bytes(length);
        if length > HEADER_LIMIT {
            return Err(invalid("recording header is too large"));
        }
        let mut header = vec![0; length as usize];
        file.read_exact(&mut header)?;
        let metadata: Metadata = serde_json::from_slice(&header)?;
        let data_offset = 12 + u64::from(length);
        let expected = metadata
            .samples
            .checked_mul(FRAME_SIZE)
            .and_then(|size| data_offset.checked_add(size));
        if metadata.model != MODEL
            || metadata.time_convention != TIME_CONVENTION
            || metadata.samples < 2
            || expected != Some(file.get_ref().metadata()?.len())
            || !(1e-12..=1e20).contains(&metadata.duration_s)
            || !(1e-12..=1e20).contains(&metadata.radius_m)
            || !(0.01..=100.0).contains(&metadata.extent_in_throat_radii)
            || !(0.0..=1e8).contains(&metadata.initial_hubble_per_s)
        {
            return Err(invalid("incompatible or incomplete recording"));
        }
        let mut recording = Self {
            file,
            metadata,
            data_offset,
        };
        for i in 0..recording.metadata.events.len() {
            let event = &recording.metadata.events[i];
            let (frame, time) = (event.frame, event.time);
            if (i > 0 && recording.metadata.events[i - 1].frame > frame)
                || recording.frame(frame)?.time.to_bits() != time.to_bits()
            {
                return Err(invalid("invalid event ordering or timestamp"));
            }
        }
        Ok(recording)
    }

    pub fn metadata(&self) -> &Metadata {
        &self.metadata
    }

    pub fn frame(&mut self, index: u64) -> io::Result<Snapshot> {
        if index >= self.metadata.samples {
            return Err(invalid("snapshot index outside recording"));
        }
        self.file
            .seek(SeekFrom::Start(self.data_offset + index * FRAME_SIZE))?;
        let frame = Snapshot::read(&mut self.file)?;
        let expected = self.metadata.duration_s * index as f64 / (self.metadata.samples - 1) as f64;
        if (frame.time - expected).abs() > 8.0 * f64::EPSILON * expected {
            return Err(invalid("inconsistent snapshot coordinate time"));
        }
        let expected_scale =
            (1.0 + 1.5 * self.metadata.initial_hubble_per_s * frame.time).powf(2.0 / 3.0);
        if !approximately(frame.scale, expected_scale) {
            return Err(invalid(
                "snapshot scale is incompatible with its coordinate timestamp",
            ));
        }
        let expected_throat = self.metadata.radius_m * frame.scale;
        if !approximately(frame.throat, expected_throat) {
            return Err(invalid(
                "snapshot violates the recorded radius-scale relation",
            ));
        }
        let conserved_dust = frame.dust_density * frame.scale.powi(3);
        let initial_dust =
            3.0 * C * C * self.metadata.initial_hubble_per_s.powi(2) / (8.0 * PI * G);
        let initial_ghost = -C.powi(4) / (8.0 * PI * G * self.metadata.radius_m.powi(2));
        if !approximately(conserved_dust, initial_dust)
            || !approximately(frame.ghost_density * frame.scale.powi(2), initial_ghost)
        {
            return Err(invalid("snapshot violates the model matter invariants"));
        }
        let friedmann = 3.0 * frame.hubble.powi(2);
        let source = (8.0 * PI * G / C.powi(2)) * frame.dust_density;
        if !friedmann.is_finite()
            || !source.is_finite()
            || ((friedmann - source).abs() - frame.friedmann_residual).abs()
                > 1e-12 * friedmann.max(source)
            || !approximately(friedmann, source)
        {
            return Err(invalid("snapshot violates the recorded Friedmann relation"));
        }
        Ok(frame)
    }
}

fn approximately(a: f64, b: f64) -> bool {
    a.is_finite() && b.is_finite() && (a - b).abs() <= 1e-12 * a.abs().max(b.abs())
}

pub fn write_csv(recording: &mut Recording, mut out: impl Write) -> io::Result<()> {
    writeln!(
        out,
        "cosmic_t_s,scale_factor,throat_m,hubble_per_s,ghost_J_per_m3,dust_J_per_m3,friedmann_residual_per_s2"
    )?;
    for index in 0..recording.metadata().samples {
        let [t, a, r, h, ghost, dust, residual] = recording.frame(index)?.values();
        writeln!(
            out,
            "{t:.16e},{a:.16e},{r:.16e},{h:.16e},{ghost:.16e},{dust:.16e},{residual:.16e}"
        )?;
    }
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Config;

    #[test]
    fn replay_restores_exact_frames_and_rejects_truncation() {
        let run = Config::default().run().unwrap();
        let (metadata, frames) = generate(
            &run,
            Evolution {
                duration: 17.31,
                hubble: 0.10,
            },
        )
        .unwrap();
        let path = std::env::temp_dir().join(format!("thorne-test-replay-{}", std::process::id()));
        save(&path, &metadata, &frames).unwrap();
        let mut reader = Recording::open(&path).unwrap();
        for index in (0..frames.len()).rev() {
            let original = frames[index];
            assert_eq!(reader.frame(index as u64).unwrap(), original);
            assert!(
                (original.dust_density * original.scale.powi(3) / frames[0].dust_density - 1.0)
                    .abs()
                    < 1e-12
            );
            assert!(original.friedmann_residual <= 1e-15);
            assert_eq!(original.spatial(0.0).radius, original.throat);
        }
        let mid = interpolate(frames[8], frames[9], 0.5).unwrap();
        let exact = (1.0 + 1.5 * metadata.initial_hubble_per_s * mid.time).powf(2.0 / 3.0);
        assert!((mid.scale / exact - 1.0).abs() < 1e-12);
        assert_eq!(interpolate(frames[8], frames[9], 0.0).unwrap(), frames[8]);
        assert!(interpolate(frames[9], frames[8], 0.5).is_err());
        let mut incompatible = frames[9];
        incompatible.throat *= 2.0;
        assert!(interpolate(frames[8], incompatible, 0.5).is_err());
        let file = File::options().write(true).open(&path).unwrap();
        file.set_len(file.metadata().unwrap().len() - 1).unwrap();
        assert!(Recording::open(&path).is_err());
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn a_lazy_source_writes_and_seeks_without_collecting_frames() {
        let run = Config::default().run().unwrap();
        let (mut meta, frames) = generate(
            &run,
            Evolution {
                duration: 2.0,
                hubble: 0.0,
            },
        )
        .unwrap();
        meta.samples = 100_001;
        meta.events.clear();
        let template = frames[0];
        let frames = (0..meta.samples).map(|i| Snapshot {
            time: meta.duration_s * i as f64 / (meta.samples - 1) as f64,
            ..template
        });
        let path = std::env::temp_dir().join(format!("thorne-test-stream-{}", std::process::id()));
        save_iter(&path, &meta, frames).unwrap();
        let mut recording = Recording::open(&path).unwrap();
        assert_eq!(recording.frame(100_000).unwrap().time, 2.0);
        assert_eq!(recording.frame(1).unwrap().time, 0.00002);
        assert!(recording.frame(100_001).is_err());
        let mut file = File::options().write(true).open(&path).unwrap();
        file.seek(SeekFrom::Start(recording.data_offset + 56 * 50_001))
            .unwrap();
        file.write_all(&f64::NAN.to_le_bytes()).unwrap();
        drop(recording);
        assert!(Recording::open(&path).unwrap().frame(50_001).is_err());
        std::fs::remove_file(path).unwrap();
    }
}
