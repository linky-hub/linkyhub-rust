# \QrApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**qr_get**](QrApi.md#qr_get) | **GET** /qr | An SVG QR code pointing at the creator’s page, in their colours and optionally with their avatar.



## qr_get

> serde_json::Value qr_get(foreground, background, size, logo, margin, track, utm_medium, short_link_id)
An SVG QR code pointing at the creator’s page, in their colours and optionally with their avatar.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**foreground** | Option<**String**> |  |  |
**background** | Option<**String**> |  |  |
**size** | Option<**i32**> |  |  |
**logo** | Option<**bool**> |  |  |
**margin** | Option<**i32**> |  |  |
**track** | Option<**bool**> |  |  |
**utm_medium** | Option<**String**> |  |  |
**short_link_id** | Option<**String**> |  |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

