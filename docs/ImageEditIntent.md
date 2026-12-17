# ImageEditIntent

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**source_path** | **String** | 字段 sourcePath / source path field。 |
**source_file_id** | Option<**i64**> | 字段 sourceFileId / source file id field。 | [optional]
**resolved_source_file_id** | Option<**i64**> | 字段 resolvedSourceFileId / resolved source file id field。 | [optional]
**source_file_name** | Option<**String**> | 字段 sourceFileName / source file name field。 | [optional]
**source_mime_type** | Option<**String**> | 字段 sourceMimeType / source mime type field。 | [optional]
**source_file_size** | Option<**i64**> | 字段 sourceFileSize / source file size field。 | [optional]
**edit_mode** | Option<**EditMode**> | 字段 editMode / edit mode field。 (enum: REPAINT_SELECTED, LOCK_SELECTED, REFERENCE_EDIT) | [optional]
**mask_boxes** | Option<[**Vec<models::NormalizedMaskBox>**](NormalizedMaskBox.md)> | 字段 maskBoxes / mask boxes field。 | [optional]
**mask_file_id** | Option<**i64**> | 字段 maskFileId / mask file id field。 | [optional]
**mask_path** | Option<**String**> | 字段 maskPath / mask path field。 | [optional]
**mask_file_name** | Option<**String**> | 字段 maskFileName / mask file name field。 | [optional]
**mask_file_size** | Option<**i64**> | 字段 maskFileSize / mask file size field。 | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


