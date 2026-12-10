# DiscountsCreateRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**code** | **String** |  | 
**kind** | **String** |  | 
**value** | **i32** | 1–100 for PERCENT; minor units for FIXED. | 
**currency** | Option<**String**> |  | [optional]
**max_redemptions** | Option<**i32**> |  | [optional]
**max_per_buyer** | Option<**i32**> |  | [optional]
**min_subtotal_cents** | Option<**i32**> |  | [optional]
**starts_at** | Option<**String**> |  | [optional]
**ends_at** | Option<**String**> |  | [optional]
**product_ids** | Option<**Vec<String>**> | Omitted: every product. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


