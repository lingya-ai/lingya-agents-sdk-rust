# WorkspaceFileVersion

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**file_id** | Option<**i64**> | 文件 ID / file ID。 |
**workspace_version_id** | **String** | 字段 workspaceVersionId / workspace version id field。 |
**version_number** | Option<**i64**> | 字段 versionNumber / version number field。 |
**change_type** | **ChangeType** | 字段 changeType / change type field。 (enum: CREATE, UPDATE, DELETE, REACTIVATE) |
**size** | Option<**i64**> | 大小（字节）或分页容量 / byte size or page size。 |
**file_name** | Option<**String**> | 文件名 / file name。 |
**mime_type** | Option<**String**> | MIME 类型 / MIME type。 |
**content_md5** | Option<**String**> | 字段 contentMd5 / content md5 field。 |
**content_sha256** | Option<**String**> | 字段 contentSha256 / content sha256 field。 |
**committed_time** | Option<**chrono::DateTime<chrono::FixedOffset>**> | 字段 committedTime / committed time field。 |
**source_message_id** | **String** | 字段 sourceMessageId / source message id field。 |
**source_conversation_id** | **String** | 字段 sourceConversationId / source conversation id field。 |
**last_tool_call_id** | Option<**String**> | 字段 lastToolCallId / last tool call id field。 |

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


