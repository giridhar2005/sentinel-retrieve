//! Qdrant collection schema and payload index definitions.

use qdrant_client::qdrant::{
    BinaryQuantizationBuilder, CreateCollectionBuilder, CreateFieldIndexCollectionBuilder,
    Distance, FieldType, VectorParamsBuilder, VectorsConfigBuilder,
};
use qdrant_client::Qdrant;

use crate::embed::DenseEmbedder;
use crate::error::{IndexError, IndexResult};

/// Manages collection provisioning and payload indexes.
pub struct SchemaManager<'a> {
    client: &'a Qdrant,
    collection_name: &'a str,
}

impl<'a> SchemaManager<'a> {
    /// Named vector identifier for dense embeddings.
    pub const DENSE_VECTOR_NAME: &'static str = "dense";

    /// Constructs a new [`SchemaManager`].
    #[must_use]
    pub fn new(client: &'a Qdrant, collection_name: &'a str) -> Self {
        Self {
            client,
            collection_name,
        }
    }

    /// Creates the multi-tenant collection with binary quantization if not already present.
    ///
    /// # Errors
    /// Returns [`IndexError::Qdrant`] on network or cluster errors.
    pub async fn ensure_collection(&self) -> IndexResult<()> {
        let collections = self
            .client
            .list_collections()
            .await
            .map_err(|e| IndexError::Qdrant(e.to_string()))?;

        let exists = collections
            .collections
            .iter()
            .any(|c| c.name == self.collection_name);

        if !exists {
            let mut vectors_builder = VectorsConfigBuilder::default();
            vectors_builder.add_named_vector_params(
                Self::DENSE_VECTOR_NAME,
                VectorParamsBuilder::new(DenseEmbedder::DIMENSION as u64, Distance::Cosine).build(),
            );

            let builder = CreateCollectionBuilder::new(self.collection_name.to_string())
                .vectors_config(vectors_builder)
                .quantization_config(BinaryQuantizationBuilder::default().always_ram(true));

            self.client
                .create_collection(builder)
                .await
                .map_err(|e| IndexError::Qdrant(e.to_string()))?;

            // Create payload index on tenant_id for strict multi-tenant ACL filtering
            let tenant_idx = CreateFieldIndexCollectionBuilder::new(
                self.collection_name,
                "tenant_id",
                FieldType::Keyword,
            );

            self.client
                .create_field_index(tenant_idx)
                .await
                .map_err(|e| IndexError::Qdrant(e.to_string()))?;

            // Create payload index on document_id for document scoping
            let doc_idx = CreateFieldIndexCollectionBuilder::new(
                self.collection_name,
                "document_id",
                FieldType::Keyword,
            );

            self.client
                .create_field_index(doc_idx)
                .await
                .map_err(|e| IndexError::Qdrant(e.to_string()))?;
        }

        Ok(())
    }
}
