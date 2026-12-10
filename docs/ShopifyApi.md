# \ShopifyApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**shopify_disconnect**](ShopifyApi.md#shopify_disconnect) | **DELETE** /shopify | Disconnect Shopify and delete the products it created.
[**shopify_get**](ShopifyApi.md#shopify_get) | **GET** /shopify | The connected Shopify store, if any, and how its last sync went. Never the token.
[**shopify_sync**](ShopifyApi.md#shopify_sync) | **POST** /shopify/sync | Pull the Shopify store’s products in, updating ones already synced.



## shopify_disconnect

> serde_json::Value shopify_disconnect()
Disconnect Shopify and delete the products it created.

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

> serde_json::Value shopify_sync()
Pull the Shopify store’s products in, updating ones already synced.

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

