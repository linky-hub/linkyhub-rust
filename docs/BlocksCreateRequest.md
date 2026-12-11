# BlocksCreateRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | **String** | A block type, e.g. LINK, TEXT, PRODUCT. | 
**after_block_id** | Option<**String**> |  | [optional]
**settings** | Option<[**serde_json::Value**](.md)> | Checked against the block type’s schema. | [optional]
**style** | Option<[**models::BlocksCreateRequestStyle**](blocks_create_request_style.md)> |  | [optional]
**dry_run** | Option<**bool**> | Validate only: returns the settings as they would be saved, and creates nothing. | [optional]
**allow_empty** | Option<**bool**> | Allow a block whose required content (e.g. SOCIAL items, GALLERY images) is empty. Off by default: such blocks render nothing. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


