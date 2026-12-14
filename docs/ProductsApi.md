# \ProductsApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**products_create**](ProductsApi.md#products_create) | **POST** /products | Create a product, and the block that sells it, with optional images and variants. Live immediately. An optional Idempotency-Key header makes a retry return the first product (kept 24 hours).
[**products_delete**](ProductsApi.md#products_delete) | **DELETE** /products/{productId} | Delete a product that has never sold, and its block. Sold products can only be deactivated.
[**products_files_add**](ProductsApi.md#products_files_add) | **POST** /products/{productId}/files | Attach a file buyers receive after paying (multipart, part \"file\"; ≤500 MB).
[**products_files_delete**](ProductsApi.md#products_files_delete) | **DELETE** /products/{productId}/files/{assetId} | Remove a delivered file. Buyers who already downloaded it keep their copy.
[**products_get**](ProductsApi.md#products_get) | **GET** /products/{productId} | One product in full, with its images and variants.
[**products_list**](ProductsApi.md#products_list) | **GET** /products | Products, newest first, with prices, images, variants, stock and sales. Paginated.
[**products_make_course**](ProductsApi.md#products_make_course) | **POST** /products/{productId}/course | Turn a product into a course, so buyers get its lessons.
[**products_update**](ProductsApi.md#products_update) | **PATCH** /products/{productId} | Change a product. Only the fields sent change; images replace the whole gallery.



## products_create

> models::ProductsList200ResponseDataInner products_create(products_create_request, idempotency_key)
Create a product, and the block that sells it, with optional images and variants. Live immediately. An optional Idempotency-Key header makes a retry return the first product (kept 24 hours).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**products_create_request** | [**ProductsCreateRequest**](ProductsCreateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Repeating it within 24 hours returns the first product; with a different body, a 409. |  |

### Return type

[**models::ProductsList200ResponseDataInner**](products_list_200_response_data_inner.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## products_delete

> serde_json::Value products_delete(product_id, idempotency_key)
Delete a product that has never sold, and its block. Sold products can only be deactivated.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**product_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## products_files_add

> serde_json::Value products_files_add(product_id, file, idempotency_key)
Attach a file buyers receive after paying (multipart, part \"file\"; ≤500 MB).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**product_id** | **String** |  | [required] |
**file** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## products_files_delete

> serde_json::Value products_files_delete(product_id, asset_id, idempotency_key)
Remove a delivered file. Buyers who already downloaded it keep their copy.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**product_id** | **String** |  | [required] |
**asset_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## products_get

> models::ProductsList200ResponseDataInner products_get(product_id)
One product in full, with its images and variants.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**product_id** | **String** |  | [required] |

### Return type

[**models::ProductsList200ResponseDataInner**](products_list_200_response_data_inner.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## products_list

> models::ProductsList200Response products_list(limit, cursor, updated_since, external_id)
Products, newest first, with prices, images, variants, stock and sales. Paginated.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**limit** | Option<**i32**> |  |  |
**cursor** | Option<**String**> |  |  |
**updated_since** | Option<**String**> |  |  |
**external_id** | Option<**String**> |  |  |

### Return type

[**models::ProductsList200Response**](products_list_200_response.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## products_make_course

> serde_json::Value products_make_course(product_id, idempotency_key)
Turn a product into a course, so buyers get its lessons.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**product_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## products_update

> models::ProductsList200ResponseDataInner products_update(product_id, products_update_request, idempotency_key)
Change a product. Only the fields sent change; images replace the whole gallery.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**product_id** | **String** |  | [required] |
**products_update_request** | [**ProductsUpdateRequest**](ProductsUpdateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**models::ProductsList200ResponseDataInner**](products_list_200_response_data_inner.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

