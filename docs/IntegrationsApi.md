# \IntegrationsApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**integrations_delete**](IntegrationsApi.md#integrations_delete) | **DELETE** /integrations/{provider} | Disconnect a newsletter integration.
[**integrations_list**](IntegrationsApi.md#integrations_list) | **GET** /integrations | Newsletter tools new subscribers are copied to, with their last sync. Never the credentials.
[**integrations_set**](IntegrationsApi.md#integrations_set) | **PUT** /integrations/{provider} | Connect or replace a newsletter integration (paid plans). Webhooks must be https on a public host.



## integrations_delete

> serde_json::Value integrations_delete(provider, idempotency_key)
Disconnect a newsletter integration.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**provider** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## integrations_list

> models::PagesList200Response integrations_list()
Newsletter tools new subscribers are copied to, with their last sync. Never the credentials.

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


## integrations_set

> serde_json::Value integrations_set(provider, integrations_set_request, idempotency_key)
Connect or replace a newsletter integration (paid plans). Webhooks must be https on a public host.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**provider** | **String** |  | [required] |
**integrations_set_request** | [**IntegrationsSetRequest**](IntegrationsSetRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

