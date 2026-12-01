# ConversationScheduleFire

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**fire_uk** | **String** | 字段 fireUk / fire uk field。 |
**scheduled_fire_time** | **chrono::DateTime<chrono::FixedOffset>** | 字段 scheduledFireTime / scheduled fire time field。 |
**late_seconds** | **i32** | 字段 lateSeconds / late seconds field。 |
**wake_mode** | Option<**WakeMode**> | 字段 wakeMode / wake mode field。 (enum: IN_CONTEXT, STANDALONE_TURN, PROMPT_REMINDER) |
**wake_mode_source** | Option<**WakeModeSource**> | 字段 wakeModeSource / wake mode source field。 (enum: INITIAL, FALLBACK) |
**wake_delivered_time** | Option<**chrono::DateTime<chrono::FixedOffset>**> | 字段 wakeDeliveredTime / wake delivered time field。 |
**status** | **Status** | 当前状态 / current status。 (enum: PENDING, DELIVERED, MISSED, FAILED, CANCELLED) |
**error_message** | Option<**String**> | 字段 errorMessage / error message field。 |
**created_time** | **chrono::DateTime<chrono::FixedOffset>** | 创建时间 / creation time。 |

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


