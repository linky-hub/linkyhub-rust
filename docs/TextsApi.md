# \TextsApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**texts_create**](TextsApi.md#texts_create) | **POST** /texts | Draft a text broadcast to the text list.
[**texts_delete**](TextsApi.md#texts_delete) | **DELETE** /texts/{textId} | Delete a text broadcast that has not been sent. Sent ones stay as a record.
[**texts_list**](TextsApi.md#texts_list) | **GET** /texts | Text broadcasts, newest first (up to 50), with segments and delivery counts.
[**texts_measure**](TextsApi.md#texts_measure) | **POST** /texts/measure | How many SMS segments a message takes, before anything is saved.
[**texts_send**](TextsApi.md#texts_send) | **POST** /texts/{textId}/send | Send a drafted text broadcast through Hermetica.
[**texts_subscribers_create**](TextsApi.md#texts_subscribers_create) | **POST** /texts/subscribers | Add a phone number to the text list, recording the consent wording the person agreed to.
[**texts_subscribers_list**](TextsApi.md#texts_subscribers_list) | **GET** /texts/subscribers | The text list, newest first (up to 500), with when and how each person consented.
[**texts_subscribers_opt_out**](TextsApi.md#texts_subscribers_opt_out) | **POST** /texts/subscribers/opt-out | Stop texting a number. Idempotent; the consent record is kept.



## texts_create

> serde_json::Value texts_create(texts_create_request, idempotency_key)
Draft a text broadcast to the text list.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**texts_create_request** | [**TextsCreateRequest**](TextsCreateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## texts_delete

> serde_json::Value texts_delete(text_id, idempotency_key)
Delete a text broadcast that has not been sent. Sent ones stay as a record.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**text_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## texts_list

> models::PagesList200Response texts_list()
Text broadcasts, newest first (up to 50), with segments and delivery counts.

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


## texts_measure

> serde_json::Value texts_measure(texts_measure_request, idempotency_key)
How many SMS segments a message takes, before anything is saved.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**texts_measure_request** | [**TextsMeasureRequest**](TextsMeasureRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## texts_send

> serde_json::Value texts_send(text_id, idempotency_key)
Send a drafted text broadcast through Hermetica.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**text_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## texts_subscribers_create

> serde_json::Value texts_subscribers_create(texts_subscribers_create_request, idempotency_key)
Add a phone number to the text list, recording the consent wording the person agreed to.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**texts_subscribers_create_request** | [**TextsSubscribersCreateRequest**](TextsSubscribersCreateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## texts_subscribers_list

> models::PagesList200Response texts_subscribers_list()
The text list, newest first (up to 500), with when and how each person consented.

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


## texts_subscribers_opt_out

> serde_json::Value texts_subscribers_opt_out(texts_subscribers_opt_out_request, idempotency_key)
Stop texting a number. Idempotent; the consent record is kept.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**texts_subscribers_opt_out_request** | [**TextsSubscribersOptOutRequest**](TextsSubscribersOptOutRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

