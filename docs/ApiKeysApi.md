# \ApiKeysApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**api_keys_list**](ApiKeysApi.md#api_keys_list) | **GET** /api-keys | The creator’s live personal API keys, never their secrets. Creating keys stays in the dashboard.
[**api_keys_revoke**](ApiKeysApi.md#api_keys_revoke) | **DELETE** /api-keys/{keyId} | Revoke a personal API key, including the one making the call.



## api_keys_list

> models::PagesList200Response api_keys_list()
The creator’s live personal API keys, never their secrets. Creating keys stays in the dashboard.

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::PagesList200Response**](pages_list_200_response.md)

### Authorization

[personalKey](../README.md#personalKey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## api_keys_revoke

> serde_json::Value api_keys_revoke(key_id, idempotency_key)
Revoke a personal API key, including the one making the call.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**key_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

