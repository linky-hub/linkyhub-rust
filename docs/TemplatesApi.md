# \TemplatesApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**templates_list**](TemplatesApi.md#templates_list) | **GET** /templates | Templates that can be applied to a page, with a preview of each and whether the plan allows it.
[**templates_submissions**](TemplatesApi.md#templates_submissions) | **GET** /templates/submissions | Templates the creator has submitted to the gallery, and where each is in review.
[**templates_submit**](TemplatesApi.md#templates_submit) | **POST** /templates/submissions | Submit the page’s layout and look to the template gallery. Links and text are stripped first.
[**templates_withdraw**](TemplatesApi.md#templates_withdraw) | **DELETE** /templates/submissions/{templateId} | Withdraw a submission that is still waiting for review.



## templates_list

> models::PagesList200Response templates_list()
Templates that can be applied to a page, with a preview of each and whether the plan allows it.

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


## templates_submissions

> serde_json::Value templates_submissions()
Templates the creator has submitted to the gallery, and where each is in review.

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


## templates_submit

> serde_json::Value templates_submit(templates_submit_request, idempotency_key)
Submit the page’s layout and look to the template gallery. Links and text are stripped first.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**templates_submit_request** | [**TemplatesSubmitRequest**](TemplatesSubmitRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## templates_withdraw

> serde_json::Value templates_withdraw(template_id, idempotency_key)
Withdraw a submission that is still waiting for review.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**template_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

