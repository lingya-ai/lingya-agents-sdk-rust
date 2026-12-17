# ClientToolResultOutput

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**accepted** | **bool** | 结果是否被原子接收并唤醒等待线程。 / Whether the result was atomically accepted and resumed execution. |
**code** | **Code** | 业务结果码。 / Business result code. (enum: ACCEPTED, EXPIRED_OR_ALREADY_SUBMITTED) |
**message** | Option<**String**> | 消息正文 / message text。 | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


