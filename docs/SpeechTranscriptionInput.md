# SpeechTranscriptionInput

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**file_id** | **i64** | 文件 ID / file ID。 |
**asr_config_id** | Option<**i64**> | 字段 asrConfigId / asr config id field。 | [optional]
**client_request_id** | Option<**String**> | 字段 clientRequestId / client request id field。 | [optional]
**audio** | [**models::SpeechAudioProfile**](SpeechAudioProfile.md) | 字段 audio / audio field。 |
**language** | Option<**Language**> | 字段 language / language field。 (enum: AUTO, ZH, YUE, EN, JA, KO) | [optional]
**wait_millis** | Option<**i64**> | 字段 waitMillis / wait millis field。 | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


