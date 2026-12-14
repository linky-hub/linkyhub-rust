# \ProfileApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**profile_avatar_delete**](ProfileApi.md#profile_avatar_delete) | **DELETE** /me/avatar | Remove the avatar.
[**profile_avatar_upload**](ProfileApi.md#profile_avatar_upload) | **POST** /me/avatar | Replace the avatar (multipart, part \"file\"; ≤8 MB; 10 avatar uploads an hour).
[**profile_get**](ProfileApi.md#profile_get) | **GET** /me | The creator this token acts for: id, username, display name, avatar and public URL. Never their email.
[**profile_settings_get**](ProfileApi.md#profile_settings_get) | **GET** /me/settings | Everything on the settings screen except sign-in: profile, social links, timezone, language and plan.
[**profile_settings_update**](ProfileApi.md#profile_settings_update) | **PATCH** /me/settings | Change the timezone or language. Name, bio and social links are PATCH /me.
[**profile_update**](ProfileApi.md#profile_update) | **PATCH** /me | Change the display name, bio or social links. Social links replace the whole set.
[**profile_username_check**](ProfileApi.md#profile_username_check) | **GET** /me/username | Whether a username is valid and free for this creator.
[**profile_username_update**](ProfileApi.md#profile_username_update) | **PUT** /me/username | Change the username. The page moves to the new address and old links to it stop working.



## profile_avatar_delete

> serde_json::Value profile_avatar_delete(idempotency_key)
Remove the avatar.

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


## profile_avatar_upload

> serde_json::Value profile_avatar_upload(file, idempotency_key)
Replace the avatar (multipart, part \"file\"; ≤8 MB; 10 avatar uploads an hour).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**file** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## profile_get

> models::ProfileGet200Response profile_get()
The creator this token acts for: id, username, display name, avatar and public URL. Never their email.

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::ProfileGet200Response**](profile_get_200_response.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## profile_settings_get

> serde_json::Value profile_settings_get()
Everything on the settings screen except sign-in: profile, social links, timezone, language and plan.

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


## profile_settings_update

> serde_json::Value profile_settings_update(profile_settings_update_request, idempotency_key)
Change the timezone or language. Name, bio and social links are PATCH /me.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_settings_update_request** | [**ProfileSettingsUpdateRequest**](ProfileSettingsUpdateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## profile_update

> serde_json::Value profile_update(profile_update_request, idempotency_key)
Change the display name, bio or social links. Social links replace the whole set.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_update_request** | [**ProfileUpdateRequest**](ProfileUpdateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## profile_username_check

> serde_json::Value profile_username_check(username)
Whether a username is valid and free for this creator.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**username** | **String** |  | [required] |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## profile_username_update

> serde_json::Value profile_username_update(profile_username_update_request, idempotency_key)
Change the username. The page moves to the new address and old links to it stop working.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_username_update_request** | [**ProfileUsernameUpdateRequest**](ProfileUsernameUpdateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

