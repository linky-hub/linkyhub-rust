# \RevisionsApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**revisions_diff**](RevisionsApi.md#revisions_diff) | **GET** /pages/{pageId}/revisions/{revisionId}/diff | What restoring this revision would change: theme keys with before/after, blocks added, removed, changed (which fields) and whether the order differs.
[**revisions_get**](RevisionsApi.md#revisions_get) | **GET** /pages/{pageId}/revisions/{revisionId} | One revision: its theme and blocks.
[**revisions_list**](RevisionsApi.md#revisions_list) | **GET** /pages/{pageId}/revisions | Saved versions of the page, newest first: taken on publish, before a template, import, restore or draft publish.
[**revisions_restore**](RevisionsApi.md#revisions_restore) | **POST** /pages/{pageId}/revisions/{revisionId}/restore | Put a revision back on the live page (saving the current one as a revision first), or into the draft with toDraft.



## revisions_diff

> serde_json::Value revisions_diff(page_id, revision_id, against)
What restoring this revision would change: theme keys with before/after, blocks added, removed, changed (which fields) and whether the order differs.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**revision_id** | **String** |  | [required] |
**against** | Option<**String**> |  |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## revisions_get

> serde_json::Value revisions_get(page_id, revision_id)
One revision: its theme and blocks.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**revision_id** | **String** |  | [required] |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## revisions_list

> models::PagesList200Response revisions_list(page_id, limit)
Saved versions of the page, newest first: taken on publish, before a template, import, restore or draft publish.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**limit** | Option<**i32**> |  |  |

### Return type

[**models::PagesList200Response**](pages_list_200_response.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## revisions_restore

> serde_json::Value revisions_restore(page_id, revision_id, revisions_restore_request, idempotency_key)
Put a revision back on the live page (saving the current one as a revision first), or into the draft with toDraft.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**revision_id** | **String** |  | [required] |
**revisions_restore_request** | [**RevisionsRestoreRequest**](RevisionsRestoreRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

