use std::collections::HashSet;

use crate::{
    stats::{Discrite, Normal, Univariate},
    ComputeError, Fuel, Isotope, PhysicsError, Reaction,
};

/// Calculates the mean energy of the neutron emitted during DD or DT
/// fusion accounting for temperature of the incident ions.
///
/// Based on Ballabio fits, see Table III of L. Ballabio et al 1998 Nucl. Fusion 38 1723
///
/// # Args
/// - `ion_temp`: the temperature of the ions in eV.
/// - `reaction`: the two isotope that fuse, can be either 'DD' or 'DT'.
///
/// # Returns
/// - The mean neutron energy in eV.
///
/// # Errors
/// Returned `ReactionNotOccured` when given TT reaction
pub fn neutron_energy_mean(ion_temp: f64, reaction: &Reaction) -> Result<f64, PhysicsError> {
    // Taken from Ballabio fits
    // Mean unit is in eV
    if reaction == &Reaction::TT {
        return Err(PhysicsError::ReactionNotOccured);
    }
    let (a_1, a_2, a_3, a_4, mean) = match reaction {
        Reaction::DD => (
            4.69515_f64,
            -0.040_729_f64,
            0.47_f64,
            0.81844_f64,
            2.4495e6_f64,
        ),
        Reaction::DT => (
            5.30509_f64,
            2.4736e-3_f64,
            1.84_f64,
            1.3818_f64,
            14.021e6_f64,
        ),
        Reaction::TT => (f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN),
    };
    let ion_temp_kev = ion_temp / 1e3;

    // From this formula:
    // a_1 * ion_temp_kev ^ (2.0 / 3.0) /
    // (1.0 + a_2 * ion_temp_kev ^ a_3) +
    // a_4 * ion_temp_kev
    //
    // Restructure to optimize the multiplication
    let mean_delta_ev = a_4.mul_add(
        ion_temp_kev,
        a_1 * ion_temp_kev.powf(2.0 / 3.0) / a_2.mul_add(ion_temp_kev.powf(a_3), 1.0),
    ) * 1e3;
    Ok(mean + mean_delta_ev)
}

/// Calculates the standard deviation of the neutron energy emitted during DD
/// or DT fusion accounting for temperature of the incident ions.
///
/// Based on Ballabio fits, see Table III of L. Ballabio et al 1998 Nucl. Fusion 38 1723
///
/// # Args
/// - `ion_temp`: the temperature of the ions in eV.
/// - `reaction`: the two isotope that fuse, can be either 'DD' or 'DT'.
///
/// # Returns
/// - The standard deviation neutron energy in eV
///
/// # Errors
/// Returned `ReactionNotOccured` when given TT reaction
pub fn neutron_energy_std_dev(ion_temp: f64, reaction: &Reaction) -> Result<f64, PhysicsError> {
    // Taken from Ballabio fits
    // Mean unit is in eV
    if reaction == &Reaction::TT {
        return Err(PhysicsError::ReactionNotOccured);
    }
    let (w_0, a_1, a_2, a_3, a_4) = match reaction {
        Reaction::DD => (
            82.542_f64,
            1.7013e-3_f64,
            0.16888_f64,
            0.49_f64,
            7.9460e-4_f64,
        ),
        Reaction::DT => (
            177.259_f64,
            5.1068e-4_f64,
            7.6223e-3_f64,
            1.78_f64,
            8.7691e-5_f64,
        ),
        Reaction::TT => (f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN),
    };
    let ion_temp_kev = ion_temp / 1e3;

    // From this formula:
    // a_1 * ion_temp_kev ^ (2.0 / 3.0) /
    // (1.0 + a_2 * ion_temp_kev ^ a_3) +
    // a_4 * ion_temp_kev
    //
    // Restructure to optimize the multiplication
    let delta_ev = a_4.mul_add(
        ion_temp_kev,
        a_1 * ion_temp_kev.powf(2.0 / 3.0) / a_2.mul_add(ion_temp_kev.powf(a_3), 1.0),
    ) * 1e3;

    // 2.3548200450309493 on the line below comes from equation 2* math.sqrt(math.log(2)*2)
    // Converting keV^2 back to ev^2
    let variance_ev = ((w_0 * (1.0 + delta_ev)).powi(2) * ion_temp_kev)
        / (2.354_820_045_030_949_3_f64.powi(2) * 1e6);
    Ok(variance_ev.sqrt())
}

/// Determine fusion rector based on fuels.
///
/// # Args
/// - `fuels` : vector of isotopes and atom fractions struct
///
/// # Returns
/// - vector of fusion reactions
#[must_use]
pub fn get_reactions_from_fuels(fuels: &[Fuel]) -> Vec<Reaction> {
    let unique_isotopes: HashSet<Isotope> = fuels
        .iter()
        .map(|f| f.isotope.clone())
        .collect::<HashSet<Isotope>>();
    if unique_isotopes == HashSet::from([Isotope::Tritium]) {
        return vec![Reaction::TT];
    } else if unique_isotopes == HashSet::from([Isotope::Deuterium]) {
        return vec![Reaction::DD];
    }
    vec![Reaction::DD, Reaction::DT, Reaction::TT]
}

/// Finds the energy distribution and their relative strengths.
///
/// # Args
/// - `ion_temp`: the temperature of the ions in eV.
/// - `fuels` : vector of isotopes and atom fractions struct
///
/// # Returns
/// - Energy distribution
///
/// # Errors
/// Returned `ComputeError` if related to computational fault
///
/// # Panics
/// - panics when generating neutron energy `mean` and `std_dev`
pub fn get_netron_energy_distribution(
    ion_temp: f64,
    fuels: &[Fuel],
) -> Result<Box<dyn Univariate>, ComputeError> {
    let sum_fuel_isotopes: f64 = fuels.iter().map(|f| f.atom_fraction).sum();
    if (sum_fuel_isotopes - 1.0).abs() > 1e-3_f64 {
        return Err(ComputeError::ValueError(
            "Isotopes sum must be 1.0!".to_string(),
        ));
    }

    // Quick sanitize fuels
    for fuel in fuels {
        if fuel.isotope.ne(&Isotope::Tritium) || fuel.isotope.ne(&Isotope::Deuterium) {
            return Err(ComputeError::ValueError(
                "Fuel dictionary keys must be either D or T".to_string(),
            ));
        }
        if fuel.atom_fraction < 0.0 {
            return Err(ComputeError::ValueError(
                "Fuel dictionary values must be above 0.0".to_string(),
            ));
        }
        if fuel.atom_fraction > 1.0 {
            return Err(ComputeError::ValueError(
                "Fuel dictionary values must be bellow 1.0".to_string(),
            ));
        }
    }
    // 1.0 neutron yield, all reactions scaled by this value
    let num_of_vals = 100;

    // single grid for TT neutrons
    let e_pspec = ndarray::linspace(0.0_f64, 12e6_f64, num_of_vals);
    let deu_deu_mean = neutron_energy_mean(ion_temp, &Reaction::DD);
    let deu_deu_std_dev = neutron_energy_std_dev(ion_temp, &Reaction::DD);
    let deu_tri_mean = neutron_energy_mean(ion_temp, &Reaction::DT);
    let deu_tri_std_dev = neutron_energy_std_dev(ion_temp, &Reaction::DT);

    let reactions = get_reactions_from_fuels(fuels);

    if reactions.len() == 1 {
        match reactions.first() {
            Some(Reaction::TT) => {
                let strenght = 1.0;
                // TODO: Calculate tabular distribution for TT reaction
                todo!();
            }
            Some(Reaction::DD) => {
                let deu_deu_source = Normal {
                    mean: deu_deu_mean.unwrap(),
                    std_dev: deu_deu_std_dev.unwrap(),
                    lower: None,
                    upper: None,
                };
                return Ok(Box::new(deu_deu_source));
            }
            Some(Reaction::DT) | None => {
                return Err(ComputeError::ValueError(
                    "Missing valid reaction".to_string(),
                ));
            }
        }
    }

    Ok(Box::new(Discrite {
        x: vec![0.0, 1.0],
        p: vec![0.5, 0.5],
        bias: None,
    }))
}
