use statrs::distribution::Continuous;

pub struct Discrite {
    /// Value of random variable
    pub x: Vec<f64>,
    /// Discrite probability for each x value
    pub p: Vec<f64>,
    /// Alternative discrete probabilities for biased sampling.
    /// Default to None for unbiased sampling.
    pub bias: Option<Vec<f64>>,
}

/// Normally Distributed Sampling.
///
/// The Normal Distribution is characterized by two parameters `miu` and `omega`
/// and has density function `p(X)dX = 1/(sqrt(2*phi) * omega) * exp(-(X-miu)^2/(2*omega^2))`
pub struct Normal {
    /// Mean value of distribution
    pub mean: f64,
    /// Standard Deviation value of distribution
    pub std_dev: f64,
    /// Lower truncation bound. Defaults to -infinity (no lower bound).
    pub lower: Option<f64>,
    /// Upper truncation bound. Defaults to +infinity (no upper bound).
    pub upper: Option<f64>,
}

impl Normal {
    /// Determine if the normal distribution is truncated or not
    ///
    /// # Panics
    /// Panic should be handled but in case it occured, check the unwrap call.
    #[must_use]
    pub fn is_truncated(&self) -> bool {
        if self.lower.is_none() || self.upper.is_none() {
            return false;
        }
        self.lower.unwrap() > f64::NEG_INFINITY || self.upper.unwrap() < f64::INFINITY
    }

    /// Evaluate Probabililty Density Function (PDF) at x.
    ///
    /// # Return
    /// - normalized value for truncated distribution.
    ///
    /// # Panics
    /// Panic if failed to build normal distribttion with `statrs` or failed to
    /// unwrap lower and upper bounds
    #[must_use]
    pub fn evaluate(&self, x: f64) -> f64 {
        // TODO: implement truncated
        statrs::distribution::Normal::new(self.mean, self.std_dev)
            .unwrap()
            .pdf(x)
    }
}
