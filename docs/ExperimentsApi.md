# \ExperimentsApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**experiments_create**](ExperimentsApi.md#experiments_create) | **POST** /experiments | Start an A/B test on a block (stopped until started). Both variants begin as the block’s current settings.
[**experiments_delete**](ExperimentsApi.md#experiments_delete) | **DELETE** /experiments/{experimentId} | Delete a test and its numbers. The block keeps its current settings.
[**experiments_list**](ExperimentsApi.md#experiments_list) | **GET** /experiments | A/B tests on the main page, each variant with impressions, conversions and rate.
[**experiments_promote**](ExperimentsApi.md#experiments_promote) | **POST** /experiments/{experimentId}/promote | Make a variant the block’s real settings and stop the test.
[**experiments_start**](ExperimentsApi.md#experiments_start) | **POST** /experiments/{experimentId}/start | Start (or resume) showing the variants to visitors.
[**experiments_stop**](ExperimentsApi.md#experiments_stop) | **POST** /experiments/{experimentId}/stop | Stop the test; every visitor sees the block as it is.
[**experiments_update_variant**](ExperimentsApi.md#experiments_update_variant) | **PATCH** /experiments/variants/{variantId} | Change a variant’s block settings and its share of traffic.



## experiments_create

> serde_json::Value experiments_create(experiments_create_request, idempotency_key)
Start an A/B test on a block (stopped until started). Both variants begin as the block’s current settings.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**experiments_create_request** | [**ExperimentsCreateRequest**](ExperimentsCreateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## experiments_delete

> serde_json::Value experiments_delete(experiment_id, idempotency_key)
Delete a test and its numbers. The block keeps its current settings.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**experiment_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## experiments_list

> models::PagesList200Response experiments_list()
A/B tests on the main page, each variant with impressions, conversions and rate.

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


## experiments_promote

> serde_json::Value experiments_promote(experiment_id, experiments_promote_request, idempotency_key)
Make a variant the block’s real settings and stop the test.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**experiment_id** | **String** |  | [required] |
**experiments_promote_request** | [**ExperimentsPromoteRequest**](ExperimentsPromoteRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## experiments_start

> serde_json::Value experiments_start(experiment_id, idempotency_key)
Start (or resume) showing the variants to visitors.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**experiment_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## experiments_stop

> serde_json::Value experiments_stop(experiment_id, idempotency_key)
Stop the test; every visitor sees the block as it is.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**experiment_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## experiments_update_variant

> serde_json::Value experiments_update_variant(variant_id, experiments_update_variant_request, idempotency_key)
Change a variant’s block settings and its share of traffic.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**variant_id** | **String** |  | [required] |
**experiments_update_variant_request** | [**ExperimentsUpdateVariantRequest**](ExperimentsUpdateVariantRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

