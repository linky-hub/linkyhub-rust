# \VariantsApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**variants_create**](VariantsApi.md#variants_create) | **POST** /products/{productId}/variants | Add a size, colour or other option. Buyers must then pick one at checkout.
[**variants_delete**](VariantsApi.md#variants_delete) | **DELETE** /variants/{variantId} | Delete a variant. Past orders keep their amounts.
[**variants_inventory**](VariantsApi.md#variants_inventory) | **PUT** /variants/{variantId}/inventory | Set one variant’s stock; null means untracked.
[**variants_update**](VariantsApi.md#variants_update) | **PATCH** /variants/{variantId} | Change a variant’s name, SKU, price, stock, order or availability.



## variants_create

> serde_json::Value variants_create(product_id, products_create_request_variants_inner, idempotency_key)
Add a size, colour or other option. Buyers must then pick one at checkout.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**product_id** | **String** |  | [required] |
**products_create_request_variants_inner** | [**ProductsCreateRequestVariantsInner**](ProductsCreateRequestVariantsInner.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## variants_delete

> serde_json::Value variants_delete(variant_id, idempotency_key)
Delete a variant. Past orders keep their amounts.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**variant_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## variants_inventory

> serde_json::Value variants_inventory(variant_id, inventory_set_request, idempotency_key)
Set one variant’s stock; null means untracked.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**variant_id** | **String** |  | [required] |
**inventory_set_request** | [**InventorySetRequest**](InventorySetRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## variants_update

> serde_json::Value variants_update(variant_id, variants_update_request, idempotency_key)
Change a variant’s name, SKU, price, stock, order or availability.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**variant_id** | **String** |  | [required] |
**variants_update_request** | [**VariantsUpdateRequest**](VariantsUpdateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

