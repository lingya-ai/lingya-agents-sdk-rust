# ChunkKnowledgeCitation

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | **Type** | 类型判别值 / type discriminator。 (enum: CHUNK) |
**chunk_id** | **i64** | 字段 chunkId / chunk id field。 |
**from_subchunk** | **bool** | 字段 fromSubchunk / from subchunk field。 |
**main_chunk_score** | Option<**f64**> | 字段 mainChunkScore / main chunk score field。 | [optional]
**matched_subchunks** | [**Vec<models::SubchunkMatch>**](SubchunkMatch.md) | 字段 matchedSubchunks / matched subchunks field。 |
**score** | **f64** | 字段 score / score field。 |
**source** | **Source** | 字段 source / source field。 (enum: VECTOR, FULLTEXT, HYBRID, GRAPH, TRAJECTORY, DIRECT) |
**reference_id** | Option<**i64**> | 字段 referenceId / reference id field。 | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


