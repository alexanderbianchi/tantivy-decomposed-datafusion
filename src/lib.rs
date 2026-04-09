//! Decomposed three-table DataFusion provider for tantivy.
//!
//! Three separate DataSources (fast fields, inverted index, stored documents)
//! joined via HashJoinExec on (_doc_id, _segment_ord). Requires custom
//! optimizer rules to push operations across join boundaries.
//!
//! For the recommended unified single-table approach, see
//! [tantivy-datafusion](https://github.com/alexanderbianchi/tantivy-datafusion).

pub(crate) mod agg_exec;
pub mod agg_pushdown;
pub mod agg_translator;
pub mod catalog;
pub mod document_provider;
pub mod fast_field_reader;
pub mod filter_pushdown;
pub mod full_text_udf;
pub mod index_opener;
pub mod inverted_index_provider;
pub mod schema_mapping;
pub mod table_provider;
pub mod ordinal_group_by;
pub(crate) mod plan_traversal;
pub mod topk_pushdown;
pub mod unified_provider;
pub(crate) mod util;
pub mod warmup;

pub use agg_translator::{create_session_with_pushdown, execute_aggregations, translate_aggregations};
pub use catalog::{TantivyCatalog, TantivySchema};
pub use document_provider::{DocumentDataSource, TantivyDocumentProvider};
pub use filter_pushdown::FastFieldFilterPushdown;
pub use full_text_udf::{extract_full_text_call, full_text_udf};
pub use index_opener::{DirectIndexOpener, IndexOpener, OpenerMetadata};
pub use inverted_index_provider::{InvertedIndexDataSource, TantivyInvertedIndexProvider};
pub use schema_mapping::{tantivy_schema_to_arrow, tantivy_schema_to_arrow_from_index};
pub use table_provider::{FastFieldDataSource, TantivyTableProvider};
pub use topk_pushdown::TopKPushdown;
pub use unified_provider::UnifiedTantivyTableProvider;
