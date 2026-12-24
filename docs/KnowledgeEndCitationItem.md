# KnowledgeEndCitationItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | **String** | 引用类型（CHUNK / ENTITY / CLAIM）。 / Citation type (CHUNK / ENTITY / CLAIM). |
**reference_id** | **i64** | 对应实体的真实主键 ID。 / Primary key ID of the referenced knowledge entity. |
**document_id** | Option<**i64**> | 关联文档 ID（仅 CHUNK 类型非空）。 / Associated document ID (non-null for CHUNK citations). | [optional]
**knowledge_base_id** | Option<**i64**> | 关联知识库 ID。 / Associated knowledge base ID. | [optional]
**version_id** | Option<**i64**> | 关联知识版本 ID。 / Associated knowledge version ID. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


