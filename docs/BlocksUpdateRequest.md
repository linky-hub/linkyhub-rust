# BlocksUpdateRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**settings** | Option<[**serde_json::Value**](.md)> | The full settings; checked against the block type’s schema. | [optional]
**hidden** | Option<**bool**> |  | [optional]
**style** | Option<[**models::BlocksUpdateRequestStyle**](blocks_update_request_style.md)> |  | [optional]
**visible_from** | Option<**String**> |  | [optional]
**visible_until** | Option<**String**> |  | [optional]
**dry_run** | Option<**bool**> | Validate the settings only; changes nothing. | [optional]
**allow_empty** | Option<**bool**> | Allow emptying the type’s required content (see blocks.create). | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


