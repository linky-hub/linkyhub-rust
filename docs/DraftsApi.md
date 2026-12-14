# \DraftsApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**drafts_discard**](DraftsApi.md#drafts_discard) | **DELETE** /pages/{pageId}/draft | Throw the draft away. The live page is unchanged.
[**drafts_get**](DraftsApi.md#drafts_get) | **GET** /pages/{pageId}/draft | The page’s unpublished draft (theme and blocks). With no draft, the live page, as the starting point for one; exists says which.
[**drafts_preview**](DraftsApi.md#drafts_preview) | **GET** /pages/{pageId}/draft/preview | A signed link that renders the draft (or the live page if there is none) for 24 hours. Anyone with the link can view it; it is never indexed.
[**drafts_publish**](DraftsApi.md#drafts_publish) | **POST** /pages/{pageId}/draft/publish | Copy the draft onto the live page in one step and clear it. The previous live page is saved as a revision (returned), so this can be undone. If the live page changed after the draft was started, answers 409 conflict with details { since, diff } (what changed live) and publishes nothing; send force: true to publish anyway. Does not change whether the page is online: see pages.publish.
[**drafts_revoke_previews**](DraftsApi.md#drafts_revoke_previews) | **POST** /pages/{pageId}/draft/preview/revoke | Revokes every preview link issued so far for this page; links made afterwards work as usual.
[**drafts_save**](DraftsApi.md#drafts_save) | **PUT** /pages/{pageId}/draft | Write the draft without touching the live page. Send theme, blocks, profile, seo or any mix; what you omit is kept from the current draft (or the live page). Blocks are the whole ordered list: keep an existing block by sending its id. Profile and seo are merged field by field and set on the live page when the draft is published (same shapes as page-as-code).



## drafts_discard

> serde_json::Value drafts_discard(page_id, idempotency_key)
Throw the draft away. The live page is unchanged.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## drafts_get

> serde_json::Value drafts_get(page_id)
The page’s unpublished draft (theme and blocks). With no draft, the live page, as the starting point for one; exists says which.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## drafts_preview

> serde_json::Value drafts_preview(page_id)
A signed link that renders the draft (or the live page if there is none) for 24 hours. Anyone with the link can view it; it is never indexed.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## drafts_publish

> serde_json::Value drafts_publish(page_id, drafts_publish_request, idempotency_key)
Copy the draft onto the live page in one step and clear it. The previous live page is saved as a revision (returned), so this can be undone. If the live page changed after the draft was started, answers 409 conflict with details { since, diff } (what changed live) and publishes nothing; send force: true to publish anyway. Does not change whether the page is online: see pages.publish.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**drafts_publish_request** | [**DraftsPublishRequest**](DraftsPublishRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## drafts_revoke_previews

> serde_json::Value drafts_revoke_previews(page_id, idempotency_key)
Revokes every preview link issued so far for this page; links made afterwards work as usual.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## drafts_save

> serde_json::Value drafts_save(page_id, drafts_save_request, idempotency_key)
Write the draft without touching the live page. Send theme, blocks, profile, seo or any mix; what you omit is kept from the current draft (or the live page). Blocks are the whole ordered list: keep an existing block by sending its id. Profile and seo are merged field by field and set on the live page when the draft is published (same shapes as page-as-code).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**drafts_save_request** | [**DraftsSaveRequest**](DraftsSaveRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

