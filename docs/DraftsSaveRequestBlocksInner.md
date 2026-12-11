# DraftsSaveRequestBlocksInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> | An existing block id to keep (with its clicks and product); omit for a new block. | [optional]
**key** | Option<**String**> | Stable name from a page spec; unique per page. | [optional]
**r#type** | **String** |  | 
**settings** | Option<[**serde_json::Value**](.md)> |  | [optional]
**style** | Option<[**models::DraftsSaveRequestBlocksInnerStyle**](drafts_save_request_blocks_inner_style.md)> |  | [optional]
**hidden** | Option<**bool**> |  | [optional]
**locales** | Option<[**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md)> | By language: this block’s translation override (text, swapped media, list items, _hidden). Omitted keeps what the live page has. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


