# ClientToolCallStatusOutput

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**pending** | **bool** | 该调用是否仍在等待客户端提交结果。 / Whether this client-tool call is still awaiting a result. |
**call_id** | Option<**String**> | 字段 callId / call id field。 | [optional]
**tool_call_id** | Option<**String**> | 字段 toolCallId / tool call id field。 | [optional]
**tool_name** | Option<**String**> | 字段 toolName / tool name field。 | [optional]
**arguments** | Option<**std::collections::HashMap<String, serde_json::Value>**> | 挂起调用的参数对象；非挂起时为 null。 / Structured arguments of the pending call; null when no longer pending. | [optional]
**server_now** | Option<**chrono::DateTime<chrono::FixedOffset>**> | 字段 serverNow / server now field。 | [optional]
**remaining_seconds** | Option<**i64**> | 字段 remainingSeconds / remaining seconds field。 | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


