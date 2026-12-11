# \MediaKitApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**media_kit_get**](MediaKitApi.md#media_kit_get) | **GET** /media-kit | The media kit: its copy, which numbers it shows, whether it is published, and its private link.
[**media_kit_rotate_link**](MediaKitApi.md#media_kit_rotate_link) | **POST** /media-kit/rotate-link | Give the media kit a new private link. Links already sent stop working.
[**media_kit_update**](MediaKitApi.md#media_kit_update) | **PUT** /media-kit | Replace the media kit’s copy and switches. Publishing it needs a paid plan.



## media_kit_get

> serde_json::Value media_kit_get()
The media kit: its copy, which numbers it shows, whether it is published, and its private link.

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


## media_kit_rotate_link

> serde_json::Value media_kit_rotate_link(idempotency_key)
Give the media kit a new private link. Links already sent stop working.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## media_kit_update

> serde_json::Value media_kit_update(media_kit_update_request, idempotency_key)
Replace the media kit’s copy and switches. Publishing it needs a paid plan.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**media_kit_update_request** | [**MediaKitUpdateRequest**](MediaKitUpdateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

