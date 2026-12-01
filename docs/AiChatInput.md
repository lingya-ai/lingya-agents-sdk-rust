# AiChatInput

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**query** | Option<**String**> | 用户消息内容；只上传附件时可为空串，query 与 files 至少一个非空。 / Message text; may be empty when sending attachments only. At least one of query or files must be non-empty. | [optional]
**conversation_id** | Option<**String**> | 会话 ID / conversation ID。 | [optional]
**chat_model_spec** | Option<[**models::ChatModelSpec**](ChatModelSpec.md)> | 字段 chatModelSpec / chat model spec field。 | [optional]
**files** | Option<[**Vec<models::AiChatFileRef>**](AiChatFileRef.md)> | 字段 files / files field。 | [optional]
**plan_mode** | Option<**bool**> | 计划模式；省略时沿用会话设置。 / Plan mode; omitted values preserve the conversation setting. | [optional]
**goal_mode** | Option<**bool**> | 创建新目标；不能与计划模式同时开启，目标正文最多 4000 字符。 / Create a goal; cannot be enabled together with plan mode, and the objective is limited to 4000 characters. | [optional]
**reference_conversations** | Option<[**Vec<models::ConversationReferenceInput>**](ConversationReferenceInput.md)> | 本条消息显式引用的历史会话；只表达意图，不授予读取权限。 / Historical conversations explicitly referenced by this message; intent only and grants no read access. | [optional]
**conversation_group_id** | Option<**i64**> | 字段 conversationGroupId / conversation group id field。 | [optional]
**client_message_id** | Option<**String**> | 字段 clientMessageId / client message id field。 | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


