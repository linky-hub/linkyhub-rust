# \AffiliatesApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**affiliates_list**](AffiliatesApi.md#affiliates_list) | **GET** /affiliates | People promoting the creator, their sales and what they are owed.
[**affiliates_mark_paid**](AffiliatesApi.md#affiliates_mark_paid) | **POST** /affiliates/{affiliateId}/mark-paid | Record that what an affiliate is owed has been paid. A bookkeeping mark; no money moves.
[**affiliates_program_get**](AffiliatesApi.md#affiliates_program_get) | **GET** /affiliates/program | The creator’s affiliate programme terms, or null if they have never run one.
[**affiliates_program_set**](AffiliatesApi.md#affiliates_program_set) | **PUT** /affiliates/program | Start, change or pause the affiliate programme. Past sales keep the rate they earned at.
[**affiliates_update**](AffiliatesApi.md#affiliates_update) | **PATCH** /affiliates/{affiliateId} | Approve, reject or suspend an affiliate.



## affiliates_list

> models::PagesList200Response affiliates_list()
People promoting the creator, their sales and what they are owed.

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


## affiliates_mark_paid

> serde_json::Value affiliates_mark_paid(affiliate_id, idempotency_key)
Record that what an affiliate is owed has been paid. A bookkeeping mark; no money moves.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**affiliate_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## affiliates_program_get

> serde_json::Value affiliates_program_get()
The creator’s affiliate programme terms, or null if they have never run one.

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


## affiliates_program_set

> serde_json::Value affiliates_program_set(affiliates_program_set_request, idempotency_key)
Start, change or pause the affiliate programme. Past sales keep the rate they earned at.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**affiliates_program_set_request** | [**AffiliatesProgramSetRequest**](AffiliatesProgramSetRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## affiliates_update

> serde_json::Value affiliates_update(affiliate_id, affiliates_update_request, idempotency_key)
Approve, reject or suspend an affiliate.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**affiliate_id** | **String** |  | [required] |
**affiliates_update_request** | [**AffiliatesUpdateRequest**](AffiliatesUpdateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

