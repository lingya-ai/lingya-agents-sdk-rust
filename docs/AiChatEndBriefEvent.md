# AiChatEndBriefEvent

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | **Type** | 类型判别值 / type discriminator。 (enum: end) |
**execution_time_millis** | **i64** | 字段 executionTimeMillis / execution time millis field。 |
**total_usage** | [**models::EventUsage**](EventUsage.md) | 字段 totalUsage / total usage field。 |
**message_context_usage_ratio** | Option<**f64**> | 字段 messageContextUsageRatio / message context usage ratio field。 | [optional]
**context_window_usage** | Option<[**models::ConversationContextUsage**](ConversationContextUsage.md)> | 字段 contextWindowUsage / context window usage field。 | [optional]
**artifacts** | [**Vec<models::ArtifactInfo>**](ArtifactInfo.md) | 字段 artifacts / artifacts field。 |
**non_file_artifacts** | [**Vec<models::WorkspaceNonFileArtifact>**](WorkspaceNonFileArtifact.md) | 字段 nonFileArtifacts / non file artifacts field。 |
**conflict_paths** | Option<**Vec<String>**> | 字段 conflictPaths / conflict paths field。 | [optional]
**knowledge_citations** | Option<[**Vec<models::KnowledgeEndCitationItem>**](KnowledgeEndCitationItem.md)> | 回合终态权威知识引用白名单 / authoritative knowledge citation whitelist emitted at turn end。 | [optional]
**citation_validation_status** | Option<**String**> | 知识引用白名单校验状态（PASSED / NORMALIZED / SANITIZED）；未触发时为 null。 / Knowledge citation whitelist validation status (PASSED / NORMALIZED / SANITIZED); null when not triggered. | [optional]
**invalid_citation_count** | Option<**i32**> | 本轮检出的非法或幻觉引用数量；未触发时为 null。 / Number of invalid or hallucinated citations detected in this turn; null when not triggered. | [optional]
**created_time** | Option<**chrono::DateTime<chrono::FixedOffset>**> | 创建时间 / creation time。 | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


