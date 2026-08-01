use pgvector::Vector;

pub trait Embedder: Send + Sync {
    fn embed(&self, query: &str) -> Vector;
    fn ordering_op(&self) -> String;
}

pub struct FakeEmbedder {
    pub normalizing: bool,
}

impl Embedder for FakeEmbedder {
    fn embed(&self, query: &str) -> Vector {
        let vector: Vec<f32> = fake::vec![f32; 1024];
        match self.normalizing {
            true => {
                let norm = vector
                    .iter()
                    .fold(0f32, |sum, &num| sum + num.powf(2f32))
                    .sqrt();
                let normalized: Vec<f32> = vector.iter().map(|&b| b / norm).collect();
                Vector::from(normalized)
            }
            false => Vector::from(vector),
        }
    }
    fn ordering_op(&self) -> String {
        match self.normalizing {
            true => String::from("<#>"),
            false => String::from("<=>"),
        }
    }
}
