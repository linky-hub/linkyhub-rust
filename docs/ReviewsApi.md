# \ReviewsApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**reviews_list**](ReviewsApi.md#reviews_list) | **GET** /reviews | Buyer reviews, newest first (100 at most). approved=false lists those waiting for moderation.
[**reviews_moderate**](ReviewsApi.md#reviews_moderate) | **POST** /reviews/{reviewId} | Approve (shown on the product) or hide a review; delete removes it.



## reviews_list

> models::PagesList200Response reviews_list(approved, product_id)
Buyer reviews, newest first (100 at most). approved=false lists those waiting for moderation.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**approved** | Option<**String**> |  |  |
**product_id** | Option<**String**> |  |  |

### Return type

[**models::PagesList200Response**](pages_list_200_response.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## reviews_moderate

> serde_json::Value reviews_moderate(review_id, reviews_moderate_request, idempotency_key)
Approve (shown on the product) or hide a review; delete removes it.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**review_id** | **String** |  | [required] |
**reviews_moderate_request** | [**ReviewsModerateRequest**](ReviewsModerateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

