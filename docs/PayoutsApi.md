# \PayoutsApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**payouts_get**](PayoutsApi.md#payouts_get) | **GET** /payouts | Whether the creator can take payments, and through what. Read only, always.
[**payouts_refresh**](PayoutsApi.md#payouts_refresh) | **POST** /payouts/refresh | Re-read payout status from Stripe and PayPal, then read it with payouts.get. Changes nothing else.



## payouts_get

> serde_json::Value payouts_get()
Whether the creator can take payments, and through what. Read only, always.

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


## payouts_refresh

> serde_json::Value payouts_refresh()
Re-read payout status from Stripe and PayPal, then read it with payouts.get. Changes nothing else.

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

