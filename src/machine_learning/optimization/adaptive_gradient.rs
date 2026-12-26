/// Adaptive gradient (AdaGrad) optimizer for a fixed set of parameters.
///
/// Each parameter has its own learning rate. A parameter with frequent large
/// gradients takes progressively smaller steps, while a rarely updated one
/// keeps a larger step size.
///
/// See [Duchi, Hazan and Singer (2011)](https://jmlr.org/papers/v12/duchi11a.html).
pub struct AdaptiveGradient {
    learning_rate: f64,
    gradient_norms: Vec<f64>,
}

impl AdaptiveGradient {
    /// Starts with zero gradient history for each parameter.
    pub fn new(learning_rate: f64, params_len: usize) -> Self {
        Self {
            learning_rate,
            gradient_norms: vec![0.0; params_len],
        }
    }

    /// Returns the updated parameters and retains the gradient history for the next step.
    ///
    /// # Panics
    ///
    /// Panics if either slice differs in length from the initial parameter count.
    pub fn step(&mut self, gradients: &[f64], params: &[f64]) -> Vec<f64> {
        const EPSILON: f64 = 1e-8;
        assert_eq!(gradients.len(), params.len(), "one gradient per parameter");
        assert_eq!(
            params.len(),
            self.gradient_norms.len(),
            "parameter count changed"
        );

        let mut updated = Vec::with_capacity(params.len());
        for ((&param, &gradient), norm) in
            params.iter().zip(gradients).zip(&mut self.gradient_norms)
        {
            // Track sqrt(sum of squared gradients) without squaring large values directly.
            *norm = norm.hypot(gradient);
            updated.push(param - self.learning_rate * (gradient / (*norm + EPSILON)));
        }
        updated
    }
}

#[cfg(test)]
mod tests {
    use crate::machine_learning::AdaptiveGradient;

    #[test]
    fn scales_each_parameter_using_its_own_history() {
        let mut optimizer = AdaptiveGradient::new(0.5, 2);
        let params = optimizer.step(&[3.0, 0.0], &[1.0, 1.0]);
        assert!((params[0] - 0.5).abs() < 1e-8);
        assert_eq!(params[1], 1.0);

        // The first denominator is sqrt(3^2 + 4^2) = 5, the second is 4.
        let params = optimizer.step(&[4.0, -4.0], &params);
        assert!((params[0] - 0.1).abs() < 1e-8);
        assert!((params[1] - 1.5).abs() < 1e-8);
    }

    #[test]
    fn large_finite_gradients_still_update_the_parameter() {
        let mut optimizer = AdaptiveGradient::new(0.5, 1);
        let params = optimizer.step(&[1e200], &[1.0]);
        assert_eq!(params, [0.5]);
    }

    #[test]
    #[should_panic(expected = "one gradient per parameter")]
    fn rejects_a_missing_gradient() {
        let mut optimizer = AdaptiveGradient::new(0.5, 2);
        optimizer.step(&[1.0], &[1.0, 2.0]);
    }

    #[test]
    #[should_panic(expected = "parameter count changed")]
    fn rejects_a_change_in_parameter_count() {
        let mut optimizer = AdaptiveGradient::new(0.5, 2);
        optimizer.step(&[1.0], &[1.0]);
    }
}
