use pgvector::Vector;

pub enum Embedder {
    FakeEmbedder(FakeEmbedder),
}

impl Embedder {
    pub async fn embed(&self, query: &str) -> Vector {
        match self {
            Embedder::FakeEmbedder(embedder) => embedder.embed(query),
        }
    }
    pub fn ordering_op(&self) -> String {
        match self {
            Embedder::FakeEmbedder(embedder) => embedder.ordering_op(),
        }
    }
    pub fn vector_op(&self) -> String {
        match self {
            Embedder::FakeEmbedder(embedder) => embedder.vector_op(),
        }
    }
}

pub struct FakeEmbedder {
    pub normalizing: bool,
}

impl FakeEmbedder {
    fn embed(&self, _query: &str) -> Vector {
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
    fn vector_op(&self) -> String {
        match self.normalizing {
            true => String::from("vector_ip_ops"),
            false => String::from("vector_cosine_ops"),
        }
    }
}
