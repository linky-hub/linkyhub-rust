# PagesPlanRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**username** | Option<**String**> | A guard: apply refuses when it is not the page owner’s username. | [optional]
**profile** | Option<[**models::PagesPlanRequestProfile**](pages_plan_request_profile.md)> |  | [optional]
**theme** | Option<[**models::PagesPlanRequestTheme**](pages_plan_request_theme.md)> |  | [optional]
**seo** | Option<[**models::PagesPlanRequestSeo**](pages_plan_request_seo.md)> |  | [optional]
**hide_branding** | Option<**bool**> |  | [optional]
**site** | Option<**String**> | Where the page lives on your own site (Pro); null clears it. See /site. | [optional]
**link_settings** | Option<[**models::PagesPlanRequestLinkSettings**](pages_plan_request_linkSettings.md)> |  | [optional]
**blocks** | [**Vec<models::PagesPlanRequestBlocksInner>**](pages_plan_request_blocks_inner.md) |  | 
**prune** | Option<**bool**> | Remove blocks that have no key. Default false: they are left alone and listed as unmanaged. | [optional]
**prune_fields** | Option<**bool**> | Clear block settings the live block has but the spec leaves out (default false: omitted settings are kept). null on a setting always clears it. | [optional]
**allow_empty** | Option<**bool**> | Allow new blocks whose required content is empty. | [optional]
**draft** | Option<**bool**> | Compare with (plan) or write to (apply) the page’s draft instead of the live page. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


