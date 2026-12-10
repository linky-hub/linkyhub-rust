# ProductsUpdateRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | Option<**String**> |  | [optional]
**description** | Option<**String**> | Plain text; line breaks are kept. | [optional]
**images** | Option<[**Vec<models::ProductsCreateRequestImagesInner>**](products_create_request_images_inner.md)> | The whole gallery, cover first. | [optional]
**price_cents** | Option<**i32**> | In the smallest currency unit: 12.50 is 1250. | [optional]
**compare_at_cents** | Option<**i32**> | Shown struck through. Null clears it. | [optional]
**currency** | Option<**String**> | ISO 4217. Defaults to USD. | [optional]
**sold_out** | Option<**bool**> |  | [optional]
**allow_custom_amount** | Option<**bool**> | Pay what you want: the buyer picks the amount. | [optional]
**minimum_cents** | Option<**i32**> | With allowCustomAmount: the lowest amount accepted. | [optional]
**is_physical** | Option<**bool**> | Shipped goods: checkout collects a shipping address and the order waits for fulfilment. | [optional]
**is_active** | Option<**bool**> | False hides it without deleting it. | [optional]
**external_id** | Option<**String**> | Your own id for it; null clears it. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


