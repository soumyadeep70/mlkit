pub struct Perceptron<const N: usize> {
    weights: [f32; N],
    bias: f32
}

impl<const N: usize> Perceptron<N> {
    pub fn new(weights: Option<&[f32; N]>, bias: Option<f32>) -> Self {
        Self {
            weights: weights.unwrap_or(&[0.0; N]).clone(),
            bias: bias.unwrap_or(0.0),
        }
    }

    pub fn fit_epoch(&mut self, inputs: &[[f32; N]], targets: &[f32], learning_rate: f32) {
        assert_eq!(inputs.len(), targets.len(), "inputs and targets must have the same length");

        for (input, target) in inputs.iter().zip(targets.iter()) {
            let prediction = self.predict_one(input);
            let error = *target - prediction;

            for (w, x) in self.weights.iter_mut().zip(input.iter()) {
                *w += learning_rate * error * x;
            }

            self.bias += learning_rate * error;
        }
    }

    pub fn fit(&mut self, inputs: &[[f32; N]], targets: &[f32], learning_rate: f32, epochs: usize) {
        for _ in 0..epochs {
            self.fit_epoch(inputs, targets, learning_rate);
        }
    }

    pub fn predict_one(&self, input: &[f32; N]) -> f32 {
        let sum = self.weights.iter().zip(input.iter()).map(|(w, x)| w * x).sum::<f32>() + self.bias;
        if sum >= 0.0 { 1.0 } else { 0.0 }
    }

    pub fn predict(&self, inputs: &[[f32; N]]) -> Vec<f32> {
        inputs.iter().map(|x| self.predict_one(x)).collect()
    }

    pub fn num_features(&self) -> usize {
        self.weights.len()
    }

    pub fn weights(&self) -> &[f32] {
        &self.weights
    }

    pub fn bias(&self) -> f32 {
        self.bias
    }
}