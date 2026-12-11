# PagesApplyRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**spec** | [**models::PagesApplyRequestSpec**](pages_apply_request_spec.md) |  | 
**prune** | Option<**bool**> | Remove blocks that have no key. Default false: they are left alone and listed as unmanaged. | [optional]
**prune_fields** | Option<**bool**> | Clear block settings the live block has but the spec leaves out (default false: omitted settings are kept). null on a setting always clears it. | [optional]
**allow_empty** | Option<**bool**> | Allow new blocks whose required content is empty. | [optional]
**draft** | Option<**bool**> | Compare with (plan) or write to (apply) the page’s draft instead of the live page. | [optional]
**publish** | Option<**bool**> | Default true: publish the page if it is not live yet. Ignored with draft. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


