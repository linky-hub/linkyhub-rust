# \PrintOnDemandApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**print_on_demand_disconnect**](PrintOnDemandApi.md#print_on_demand_disconnect) | **DELETE** /print-on-demand | Disconnect the print provider and delete the products it created.
[**print_on_demand_get**](PrintOnDemandApi.md#print_on_demand_get) | **GET** /print-on-demand | The connected print provider, if any, and how its last sync went. Never the API key.
[**print_on_demand_sync**](PrintOnDemandApi.md#print_on_demand_sync) | **POST** /print-on-demand/sync | Pull the print provider’s catalogue into products, updating ones already synced.



## print_on_demand_disconnect

> serde_json::Value print_on_demand_disconnect()
Disconnect the print provider and delete the products it created.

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


## print_on_demand_get

> serde_json::Value print_on_demand_get()
The connected print provider, if any, and how its last sync went. Never the API key.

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


## print_on_demand_sync

> serde_json::Value print_on_demand_sync()
Pull the print provider’s catalogue into products, updating ones already synced.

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

