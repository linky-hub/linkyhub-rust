# \BlocksApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**blocks_audience**](BlocksApi.md#blocks_audience) | **PUT** /blocks/{blockId}/audience | Show a block only to some countries or devices. Empty lists show it to everyone.
[**blocks_connect_chat**](BlocksApi.md#blocks_connect_chat) | **POST** /blocks/{blockId}/chat | Turn on a CHAT block by setting up the creator’s live chat. Replies are read in the Linky Hub dashboard.
[**blocks_create**](BlocksApi.md#blocks_create) | **POST** /pages/{pageId}/blocks | Add a block to a page, after another block or at the end. Visible as soon as the page is published.
[**blocks_delete**](BlocksApi.md#blocks_delete) | **DELETE** /blocks/{blockId} | Remove a block. A product block takes its product with it.
[**blocks_duplicate**](BlocksApi.md#blocks_duplicate) | **POST** /blocks/{blockId}/duplicate | Copy a block, placing the copy straight after it.
[**blocks_move**](BlocksApi.md#blocks_move) | **POST** /blocks/{blockId}/move | Move a block between two others. Positions are computed here; never send one.
[**blocks_password**](BlocksApi.md#blocks_password) | **PUT** /blocks/{blockId}/password | Put a password on a link block, or null to remove it.
[**blocks_style**](BlocksApi.md#blocks_style) | **PUT** /blocks/{blockId}/style | Override one block’s look, for any block type: text, background, button, accent and border colours, radius, padding, font and an animation preset; device shows it on mobile or desktop only; responsive holds per-device settings overrides (e.g. { desktop: { layout: \"grid2\" } }) checked against the block’s schema. null clears it.
[**blocks_types**](BlocksApi.md#blocks_types) | **GET** /block-types | Every block type: what it is for, whether it needs Pro, whether a page can hold more than one, its settings as JSON Schema (with defaults) and the editor fields that set them.
[**blocks_update**](BlocksApi.md#blocks_update) | **PATCH** /blocks/{blockId} | Change a block’s settings, hide or show it, or schedule when it is visible.



## blocks_audience

> serde_json::Value blocks_audience(block_id, blocks_audience_request, idempotency_key)
Show a block only to some countries or devices. Empty lists show it to everyone.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**block_id** | **String** |  | [required] |
**blocks_audience_request** | [**BlocksAudienceRequest**](BlocksAudienceRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## blocks_connect_chat

> serde_json::Value blocks_connect_chat(block_id, idempotency_key)
Turn on a CHAT block by setting up the creator’s live chat. Replies are read in the Linky Hub dashboard.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**block_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## blocks_create

> serde_json::Value blocks_create(page_id, blocks_create_request, idempotency_key)
Add a block to a page, after another block or at the end. Visible as soon as the page is published.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**blocks_create_request** | [**BlocksCreateRequest**](BlocksCreateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## blocks_delete

> serde_json::Value blocks_delete(block_id, idempotency_key)
Remove a block. A product block takes its product with it.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**block_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## blocks_duplicate

> serde_json::Value blocks_duplicate(block_id, idempotency_key)
Copy a block, placing the copy straight after it.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**block_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## blocks_move

> serde_json::Value blocks_move(block_id, blocks_move_request, idempotency_key)
Move a block between two others. Positions are computed here; never send one.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**block_id** | **String** |  | [required] |
**blocks_move_request** | [**BlocksMoveRequest**](BlocksMoveRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## blocks_password

> serde_json::Value blocks_password(block_id, blocks_password_request, idempotency_key)
Put a password on a link block, or null to remove it.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**block_id** | **String** |  | [required] |
**blocks_password_request** | [**BlocksPasswordRequest**](BlocksPasswordRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## blocks_style

> serde_json::Value blocks_style(block_id, blocks_style_request, idempotency_key)
Override one block’s look, for any block type: text, background, button, accent and border colours, radius, padding, font and an animation preset; device shows it on mobile or desktop only; responsive holds per-device settings overrides (e.g. { desktop: { layout: \"grid2\" } }) checked against the block’s schema. null clears it.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**block_id** | **String** |  | [required] |
**blocks_style_request** | [**BlocksStyleRequest**](BlocksStyleRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## blocks_types

> serde_json::Value blocks_types()
Every block type: what it is for, whether it needs Pro, whether a page can hold more than one, its settings as JSON Schema (with defaults) and the editor fields that set them.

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


## blocks_update

> serde_json::Value blocks_update(block_id, blocks_update_request, idempotency_key)
Change a block’s settings, hide or show it, or schedule when it is visible.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**block_id** | **String** |  | [required] |
**blocks_update_request** | [**BlocksUpdateRequest**](BlocksUpdateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

