# \LinksApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**links_create**](LinksApi.md#links_create) | **POST** /links | Create a short link to a public URL. The slug is generated unless given.
[**links_delete**](LinksApi.md#links_delete) | **DELETE** /links/{linkId} | Delete a short link. Anyone following it afterwards gets a 404.
[**links_list**](LinksApi.md#links_list) | **GET** /links | Short links with click counts, and how many the plan allows.
[**links_options**](LinksApi.md#links_options) | **PATCH** /links/{linkId}/options | Expiry fallback URL, per-device and per-country destinations, and a password (null clears each).
[**links_stats**](LinksApi.md#links_stats) | **GET** /links/{linkId}/stats | A short link over a range: daily clicks and unique clickers, and clicks by country, device, source and campaign.
[**links_update**](LinksApi.md#links_update) | **PATCH** /links/{linkId} | Change where a short link points, its title, or switch it off.



## links_create

> serde_json::Value links_create(links_create_request, idempotency_key)
Create a short link to a public URL. The slug is generated unless given.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**links_create_request** | [**LinksCreateRequest**](LinksCreateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## links_delete

> serde_json::Value links_delete(link_id, idempotency_key)
Delete a short link. Anyone following it afterwards gets a 404.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**link_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## links_list

> models::PagesList200Response links_list()
Short links with click counts, and how many the plan allows.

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


## links_options

> serde_json::Value links_options(link_id, links_options_request, idempotency_key)
Expiry fallback URL, per-device and per-country destinations, and a password (null clears each).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**link_id** | **String** |  | [required] |
**links_options_request** | [**LinksOptionsRequest**](LinksOptionsRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## links_stats

> serde_json::Value links_stats(link_id, range)
A short link over a range: daily clicks and unique clickers, and clicks by country, device, source and campaign.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**link_id** | **String** |  | [required] |
**range** | Option<**String**> |  |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## links_update

> serde_json::Value links_update(link_id, links_update_request, idempotency_key)
Change where a short link points, its title, or switch it off.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**link_id** | **String** |  | [required] |
**links_update_request** | [**LinksUpdateRequest**](LinksUpdateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

