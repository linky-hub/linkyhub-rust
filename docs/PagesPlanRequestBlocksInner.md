# PagesPlanRequestBlocksInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**key** | **String** | Stable name, unique on the page; how apply matches blocks. | 
**r#type** | **String** | A block type, e.g. LINK; GET /block-types lists them. | 
**settings** | Option<[**serde_json::Value**](.md)> | The type’s settings. Omitted keeps an existing block’s settings (defaults for a new one); a setting set to null is cleared (back to its default). | [optional]
**style** | Option<[**models::PagesPlanRequestBlocksInnerStyle**](pages_plan_request_blocks_inner_style.md)> |  | [optional]
**visible** | Option<**bool**> | Default true for a new block; omitted keeps an existing block’s visibility. | [optional]
**responsive** | Option<[**models::PagesPlanRequestBlocksInnerResponsive**](pages_plan_request_blocks_inner_responsive.md)> |  | [optional]
**translations** | Option<[**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md)> | By language: this block’s translation override. Omitted keeps the stored translations. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


