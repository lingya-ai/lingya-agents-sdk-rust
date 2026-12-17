# ImageEditIntentInput

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**source_path** | Option<**String**> | 字段 sourcePath / source path field。 | [optional]
**source_file_id** | Option<**i64**> | 字段 sourceFileId / source file id field。 | [optional]
**edit_mode** | Option<**EditMode**> | 字段 editMode / edit mode field。 (enum: REPAINT_SELECTED, LOCK_SELECTED, REFERENCE_EDIT) | [optional][default to ReferenceEdit]
**mask_boxes** | Option<[**Vec<models::NormalizedMaskBox>**](NormalizedMaskBox.md)> | 字段 maskBoxes / mask boxes field。 | [optional]
**mask_file_id** | Option<**i64**> | 字段 maskFileId / mask file id field。 | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


