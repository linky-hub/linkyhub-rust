# \HooksApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**hooks_list**](HooksApi.md#hooks_list) | **GET** /hooks | Event subscriptions (REST hooks and Google Sheets) on this account.
[**hooks_subscribe**](HooksApi.md#hooks_subscribe) | **POST** /hooks | Subscribe an https URL to events; each delivery is a JSON POST signed with X-Linkyhub-Signature (sha256 HMAC of the body with the returned secret). Answer 410 to unsubscribe. Each event needs its read scope on the key.
[**hooks_unsubscribe**](HooksApi.md#hooks_unsubscribe) | **DELETE** /hooks/{hookId} | Remove an event subscription.



## hooks_list

> models::PagesList200Response hooks_list()
Event subscriptions (REST hooks and Google Sheets) on this account.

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


## hooks_subscribe

> serde_json::Value hooks_subscribe(hooks_subscribe_request, idempotency_key)
Subscribe an https URL to events; each delivery is a JSON POST signed with X-Linkyhub-Signature (sha256 HMAC of the body with the returned secret). Answer 410 to unsubscribe. Each event needs its read scope on the key.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**hooks_subscribe_request** | [**HooksSubscribeRequest**](HooksSubscribeRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## hooks_unsubscribe

> serde_json::Value hooks_unsubscribe(hook_id, idempotency_key)
Remove an event subscription.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**hook_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

