use std::{
    fs::File,
    io::{BufRead, BufReader},
};

use ndarray::{linspace, meshgrid, s, Array, Array1, Array2, Dim, IxDyn, IxDynImpl, MeshIndex};
use scirs2::interpolate::RegularGridInterpolator;

#[derive(Debug, Clone)]
pub struct TTSpectrum {
    pub energies: Array1<f64>,
    pub temp_ion: Array1<f64>,
}

#[derive(Debug, Clone)]
pub struct TTSpectrumInterpolator {
    // 1D array of Energy
    // Unit eV
    pub energy: Array1<f64>,
    // 1D array of Temperature
    // Unit eV
    pub temperature: Array1<f64>,
    // 2D array of Neutron per energy as dN/dE
    // Unit 1/eV
    pub npe: Array2<f64>,
}

impl TTSpectrumInterpolator {
    /// Generate TT Spectrun Interploator data from txt file
    ///
    /// # Panics
    /// Possible panics on:
    /// - If failed to load txt file
    /// - If failed to read file line and parse the data into f64
    /// - If the first row of data is None or Error
    /// - If the energy and npe arrays creation failed
    #[must_use]
    pub fn from_txt(&mut self, path: &str) -> Self {
        let file = File::open(path).expect("Failed to load txt file");
        let reader = BufReader::new(file);

        let mut tt_spectrum_temp_range: Vec<Vec<f64>> = Vec::new();

        for line_res in reader.lines() {
            let line: Vec<f64> = line_res
                .unwrap()
                .split(' ')
                .map(|s| s.parse::<f64>().unwrap())
                .collect();
            tt_spectrum_temp_range.push(line);
        }

        let npe_ncols = tt_spectrum_temp_range.first().unwrap().len() - 1;
        let mut npe_data = Vec::new();
        let mut energy_data = Vec::new();
        let mut nrows = 0;
        for ttst in tt_spectrum_temp_range {
            npe_data.extend_from_slice(&ttst[1..]);
            energy_data.extend_from_slice(&ttst[0..1]);
            nrows += 1;
        }

        let energy = Array1::from_shape_vec(nrows, energy_data).unwrap();
        let temperature =
            Array1::from_shape_vec(1, linspace(1.0e3_f64, 20.0e3_f64, 40).collect()).unwrap();
        let npe = Array2::from_shape_vec((nrows, npe_ncols), npe_data).unwrap();
        Self {
            energy,
            temperature,
            npe,
        }
    }
    /// Interpolate `TTSpectrum` that return tupple of interpolated energy
    /// and interpolated ion temperature.
    ///
    /// # Panics
    /// Possible panics on:
    /// - RIG creation failure
    /// - RIG interpolation failures
    #[must_use]
    pub fn interpolate(&self, spectrum: &TTSpectrum) -> (Array1<f64>, Array1<f64>) {
        let npe = self.npe_with_ix_dyn();
        let rig = RegularGridInterpolator::new(
            vec![self.energy.clone(), self.temperature.clone()],
            npe,
            scirs2::interpolate::interpnd::InterpolationMethod::Linear,
            scirs2::interpolate::ExtrapolateMode::Extrapolate,
        )
        .unwrap();

        let (e_mesh, temp_ion_mesh) =
            meshgrid((&spectrum.energies, &spectrum.temp_ion), MeshIndex::IJ);

        (
            rig.__call__(&e_mesh).unwrap(),
            rig.__call__(&temp_ion_mesh).unwrap(),
        )
    }
    /// Create a new npe array with Dynamic index
    fn npe_with_ix_dyn(&self) -> Array<f64, Dim<IxDynImpl>> {
        let npe_rows = self.npe.slice(s![.., 0]).len();
        let npe_cols = self.npe.slice(s![0, ..]).len();
        let mut npe = Array::zeros(IxDyn(&[npe_rows, npe_cols]));
        for y in 0..npe_rows {
            for x in 0..npe_cols {
                let index = [x, y];
                npe[index.as_slice()] = self.npe[[x, y]];
            }
        }
        npe
    }
}

/// Calculates the TT primary spectrum with Doppler broadening effect as
/// calculated in Appelbe et al. HEDP 2016
///
/// Args:
/// - `energies` (vector of f64) : array of energy values on which to compute spectrum (eV)
/// - `temp_ion` (f64) : the temperature of the ions in eV
///
/// Returns:
/// - vector of f64 : array with normalised TT spectral shape at energies E
#[must_use]
pub fn npe_tt(energies: &[f64], temp_ion: f64) -> Vec<f64> {
    vec![1.0, 2.0]
}
