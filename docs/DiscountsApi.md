# \DiscountsApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**discounts_create**](DiscountsApi.md#discounts_create) | **POST** /discounts | Create a code buyers enter at checkout. Live immediately; it costs the creator real money.
[**discounts_delete**](DiscountsApi.md#discounts_delete) | **DELETE** /discounts/{discountId} | Delete a code. Orders that used it keep their price.
[**discounts_list**](DiscountsApi.md#discounts_list) | **GET** /discounts | Discount codes, what they take off, and how often they were used.
[**discounts_update**](DiscountsApi.md#discounts_update) | **PATCH** /discounts/{discountId} | Switch a code on or off.



## discounts_create

> serde_json::Value discounts_create(discounts_create_request, idempotency_key)
Create a code buyers enter at checkout. Live immediately; it costs the creator real money.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**discounts_create_request** | [**DiscountsCreateRequest**](DiscountsCreateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## discounts_delete

> serde_json::Value discounts_delete(discount_id, idempotency_key)
Delete a code. Orders that used it keep their price.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**discount_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## discounts_list

> models::PagesList200Response discounts_list()
Discount codes, what they take off, and how often they were used.

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::PagesList200Response**](pages_list_200_response.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## discounts_update

> serde_json::Value discounts_update(discount_id, discounts_update_request, idempotency_key)
Switch a code on or off.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**discount_id** | **String** |  | [required] |
**discounts_update_request** | [**DiscountsUpdateRequest**](DiscountsUpdateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

