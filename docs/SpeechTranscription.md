# SpeechTranscription

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**task_id** | **String** | 异步任务 ID / asynchronous task ID。 |
**state** | **State** | 字段 state / state field。 (enum: RUNNING, DONE, FAILED) |
**text** | Option<**String**> | 字段 text / text field。 |
**duration_millis** | Option<**i64**> | 字段 durationMillis / duration millis field。 |
**provider** | Option<**Provider**> | 字段 provider / provider field。 (enum: onnx_sensevoice, deepseek, tencent_cloud) |
**failure_code** | Option<**String**> | 字段 failureCode / failure code field。 |
**failure_message** | Option<**String**> | 字段 failureMessage / failure message field。 |

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


