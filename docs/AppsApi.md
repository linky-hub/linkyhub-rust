# \AppsApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**apps_create**](AppsApi.md#apps_create) | **POST** /apps | Register an OAuth app owned by this account. It starts in development. The response carries the client secret, once.
[**apps_delete**](AppsApi.md#apps_delete) | **DELETE** /apps/{appId} | Delete the app. Every token it holds stops working and every creator who connected it is disconnected.
[**apps_get**](AppsApi.md#apps_get) | **GET** /apps/{appId} | One of this account’s OAuth apps.
[**apps_list**](AppsApi.md#apps_list) | **GET** /apps | The OAuth apps this account registered, newest first, with client ids and redirect URIs. Never secrets.
[**apps_rotate_secret**](AppsApi.md#apps_rotate_secret) | **POST** /apps/{appId}/rotate-secret | A new client secret, returned once. The old one keeps working for 24 hours.
[**apps_submit**](AppsApi.md#apps_submit) | **POST** /apps/{appId}/submit | Ask Linky Hub to review the app. Once approved, any creator can connect it.
[**apps_update**](AppsApi.md#apps_update) | **PATCH** /apps/{appId} | Change an app’s listing and registration. Only the fields sent change; redirectUris and scopes replace the lists.
[**apps_webhook_delete**](AppsApi.md#apps_webhook_delete) | **DELETE** /apps/{appId}/webhook | Remove the app’s webhook. Deliveries stop.
[**apps_webhook_get**](AppsApi.md#apps_webhook_get) | **GET** /apps/{appId}/webhook | The app’s webhook: url, events, createdAt and lastDeliveryAt. Never the secret. 404 when none is set.
[**apps_webhook_rotate_secret**](AppsApi.md#apps_webhook_rotate_secret) | **POST** /apps/{appId}/webhook/rotate-secret | A new signing secret, returned once. Deliveries are signed with both secrets until previousSecretExpiresAt (24 hours).
[**apps_webhook_set**](AppsApi.md#apps_webhook_set) | **PUT** /apps/{appId}/webhook | Set the app’s one webhook URL and events (https on a public host). The signing secret (whsec_…) is returned only when the webhook is first created; it is null on later calls.
[**apps_webhook_test**](AppsApi.md#apps_webhook_test) | **POST** /apps/{appId}/webhook/test | Send one signed `ping` event to the webhook URL, about your own account. The answer describes the delivery attempt.



## apps_create

> serde_json::Value apps_create(apps_create_request, idempotency_key)
Register an OAuth app owned by this account. It starts in development. The response carries the client secret, once.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**apps_create_request** | [**AppsCreateRequest**](AppsCreateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## apps_delete

> serde_json::Value apps_delete(app_id, idempotency_key)
Delete the app. Every token it holds stops working and every creator who connected it is disconnected.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**app_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## apps_get

> serde_json::Value apps_get(app_id)
One of this account’s OAuth apps.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**app_id** | **String** |  | [required] |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## apps_list

> models::PagesList200Response apps_list()
The OAuth apps this account registered, newest first, with client ids and redirect URIs. Never secrets.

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


## apps_rotate_secret

> serde_json::Value apps_rotate_secret(app_id, idempotency_key)
A new client secret, returned once. The old one keeps working for 24 hours.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**app_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## apps_submit

> serde_json::Value apps_submit(app_id, idempotency_key)
Ask Linky Hub to review the app. Once approved, any creator can connect it.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**app_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## apps_update

> serde_json::Value apps_update(app_id, apps_update_request, idempotency_key)
Change an app’s listing and registration. Only the fields sent change; redirectUris and scopes replace the lists.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**app_id** | **String** |  | [required] |
**apps_update_request** | [**AppsUpdateRequest**](AppsUpdateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## apps_webhook_delete

> serde_json::Value apps_webhook_delete(app_id, idempotency_key)
Remove the app’s webhook. Deliveries stop.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**app_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## apps_webhook_get

> serde_json::Value apps_webhook_get(app_id)
The app’s webhook: url, events, createdAt and lastDeliveryAt. Never the secret. 404 when none is set.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**app_id** | **String** |  | [required] |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## apps_webhook_rotate_secret

> serde_json::Value apps_webhook_rotate_secret(app_id, idempotency_key)
A new signing secret, returned once. Deliveries are signed with both secrets until previousSecretExpiresAt (24 hours).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**app_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## apps_webhook_set

> serde_json::Value apps_webhook_set(app_id, apps_webhook_set_request, idempotency_key)
Set the app’s one webhook URL and events (https on a public host). The signing secret (whsec_…) is returned only when the webhook is first created; it is null on later calls.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**app_id** | **String** |  | [required] |
**apps_webhook_set_request** | [**AppsWebhookSetRequest**](AppsWebhookSetRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## apps_webhook_test

> serde_json::Value apps_webhook_test(app_id, idempotency_key)
Send one signed `ping` event to the webhook URL, about your own account. The answer describes the delivery attempt.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**app_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

