# \ShopifyApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**shopify_connect**](ShopifyApi.md#shopify_connect) | **PUT** /shopify | Connect a Shopify store with a custom app’s Admin API token (paid plans), then call shopify.sync.
[**shopify_disconnect**](ShopifyApi.md#shopify_disconnect) | **DELETE** /shopify | Disconnect Shopify and delete the products it created.
[**shopify_get**](ShopifyApi.md#shopify_get) | **GET** /shopify | The connected Shopify store, if any, and how its last sync went. Never the token.
[**shopify_sync**](ShopifyApi.md#shopify_sync) | **POST** /shopify/sync | Pull the Shopify store’s products in, updating ones already synced.



## shopify_connect

> serde_json::Value shopify_connect(shopify_connect_request, idempotency_key)
Connect a Shopify store with a custom app’s Admin API token (paid plans), then call shopify.sync.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**shopify_connect_request** | [**ShopifyConnectRequest**](ShopifyConnectRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## shopify_disconnect

> serde_json::Value shopify_disconnect(idempotency_key)
Disconnect Shopify and delete the products it created.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## shopify_get

> serde_json::Value shopify_get()
The connected Shopify store, if any, and how its last sync went. Never the token.

### Parameters

This endpoint does not need any parameter.

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## shopify_sync

> serde_json::Value shopify_sync(idempotency_key)
Pull the Shopify store’s products in, updating ones already synced.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

