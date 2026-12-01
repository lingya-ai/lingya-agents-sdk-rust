# CollaborationChildSummary

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**kind** | **Kind** | 字段 kind / kind field。 (enum: ASYNC_SUBAGENT, COLLABORATION_CHILD) |
**agent_id** | **String** | 字段 agentId / agent id field。 |
**parent_conversation_id** | **String** | 字段 parentConversationId / parent conversation id field。 |
**title** | Option<**String**> | 标题 / title。 |
**lifecycle** | **Lifecycle** | 字段 lifecycle / lifecycle field。 (enum: OPEN, CLOSING, CLOSED) |
**dispatch_paused** | **bool** | 字段 dispatchPaused / dispatch paused field。 |
**pause_reason** | Option<**PauseReason**> | 字段 pauseReason / pause reason field。 (enum: MANUAL_INTERRUPT, SESSION_CLOSING) |
**execution_state** | Option<**ExecutionState**> | 字段 executionState / execution state field。 (enum: IDLE, ACQUIRED, RUNNING, INTERRUPTING, COMPLETING, RECOVERING, SUCCEEDED, FAILED, CANCELLED, EXPIRED) |
**queued_message_count** | **i64** | 字段 queuedMessageCount / queued message count field。 |
**latest_run_id** | Option<**String**> | 字段 latestRunId / latest run id field。 |
**last_update_time** | **chrono::DateTime<chrono::FixedOffset>** | 最后更新时间 / last update time。 |

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


