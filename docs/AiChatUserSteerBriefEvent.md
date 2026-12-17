# AiChatUserSteerBriefEvent

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | **Type** | 类型判别值 / type discriminator。 (enum: user-steer) |
**steer_message_id** | **String** | 字段 steerMessageId / steer message id field。 |
**query** | **String** | 用户问题 / user query。 |
**attachments** | Option<[**Vec<models::MediaAttachment>**](MediaAttachment.md)> | 字段 attachments / attachments field。 | [optional]
**reference_conversations** | Option<[**Vec<models::ConversationReference>**](ConversationReference.md)> | 字段 referenceConversations / reference conversations field。 | [optional]
**image_edit_intents** | Option<[**Vec<models::ImageEditIntent>**](ImageEditIntent.md)> | 字段 imageEditIntents / image edit intents field。 | [optional]
**execution_type** | Option<**ExecutionType**> | 字段 executionType / execution type field。 (enum: USER_MESSAGE, ASYNC_TASK_NOTIFICATION, SUBAGENT_ASYNC_EXECUTION, SUBAGENT, CONTEXT_COMPRESSION, CONTEXT_INSPECTION, COLLABORATION_TURN, COLLABORATION_STEER, COLLABORATION_NOTIFICATION, GOAL_CONTINUATION, SCHEDULE_WAKEUP) | [optional]
**created_time** | Option<**chrono::DateTime<chrono::FixedOffset>**> | 创建时间 / creation time。 | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


