# ProductsList200ResponseDataInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | 
**block_id** | Option<**String**> |  | [optional]
**kind** | **String** |  | 
**name** | **String** |  | 
**description** | Option<**String**> |  | [optional]
**images** | [**Vec<models::ProductsList200ResponseDataInnerImagesInner>**](products_list_200_response_data_inner_images_inner.md) |  | 
**price_cents** | **i32** |  | 
**compare_at_cents** | Option<**i32**> |  | [optional]
**currency** | **String** |  | 
**is_active** | **bool** |  | 
**is_physical** | **bool** |  | 
**sold_out** | **bool** |  | 
**inventory** | Option<**i32**> |  | [optional]
**variants** | [**Vec<models::ProductsList200ResponseDataInnerVariantsInner>**](products_list_200_response_data_inner_variants_inner.md) |  | 
**sales_count** | **i32** |  | 
**source** | **String** |  | 
**editable_in_place** | **bool** |  | 
**external_id** | Option<**String**> | Your own id for the product, as you set it. Other apps never see it. | [optional]
**url** | Option<**String**> | The product on the creator’s public page; null when no block sells it. | [optional]
**updated_at** | **String** | The latest change to the product or any of its variants. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


