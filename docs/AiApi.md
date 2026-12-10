# \AiApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**ai_bio**](AiApi.md#ai_bio) | **POST** /ai/bio | Draft bios, calls to action and improvements. Nothing is saved; apply a bio with profile.update.
[**ai_optimize**](AiApi.md#ai_optimize) | **POST** /ai/optimize | Review the creator’s page and suggest improvements. Nothing is changed.



## ai_bio

> serde_json::Value ai_bio(ai_bio_request)
Draft bios, calls to action and improvements. Nothing is saved; apply a bio with profile.update.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ai_bio_request** | [**AiBioRequest**](AiBioRequest.md) |  | [required] |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## ai_optimize

> serde_json::Value ai_optimize()
Review the creator’s page and suggest improvements. Nothing is changed.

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

