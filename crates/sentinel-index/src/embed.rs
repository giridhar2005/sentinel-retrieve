//! Dense embedding generation via `FastEmbed` (`bge-small-en-v1.5`).

use fastembed::{EmbeddingModel, InitOptions, TextEmbedding};

use crate::error::{IndexError, IndexResult};

/// Dense vector embedding model running locally via ONNX ($0 API cost).
pub struct DenseEmbedder {
    model: TextEmbedding,
    dimension: usize,
}

impl DenseEmbedder {
    /// Dimension of the `bge-small-en-v1.5` embeddings.
    pub const DIMENSION: usize = 384;

    /// Loads the local embedding model into memory.
    ///
    /// # Errors
    /// Returns [`IndexError::Embedding`] if model weights fail to initialize.
    pub fn try_new() -> IndexResult<Self> {
        let options = InitOptions::new(EmbeddingModel::BGESmallENV15);
        let model = TextEmbedding::try_new(options)
            .map_err(|e| IndexError::Embedding(format!("Failed to initialize FastEmbed: {e}")))?;

        Ok(Self {
            model,
            dimension: Self::DIMENSION,
        })
    }

    /// Generates dense embeddings for a single text string.
    ///
    /// # Errors
    /// Returns [`IndexError::Embedding`] if inference fails.
    pub fn embed_one(&self, text: &str) -> IndexResult<Vec<f32>> {
        let embeddings = self
            .model
            .embed(vec![text], None)
            .map_err(|e| IndexError::Embedding(e.to_string()))?;

        embeddings
            .into_iter()
            .next()
            .ok_or_else(|| IndexError::Embedding("No embedding returned".to_string()))
    }

    /// Generates dense embeddings for a batch of text documents.
    ///
    /// # Errors
    /// Returns [`IndexError::Embedding`] if batch inference fails.
    pub fn embed_batch(&self, texts: &[&str]) -> IndexResult<Vec<Vec<f32>>> {
        self.model
            .embed(texts.to_vec(), None)
            .map_err(|e| IndexError::Embedding(e.to_string()))
    }

    /// Embedding dimension.
    #[must_use]
    pub const fn dimension(&self) -> usize {
        self.dimension
    }
}
