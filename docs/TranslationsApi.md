# \TranslationsApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**translations_delete**](TranslationsApi.md#translations_delete) | **DELETE** /page/translations/{locale} | Delete a translation.
[**translations_list**](TranslationsApi.md#translations_list) | **GET** /page/translations | The main page’s language, its translations, which settings of each block are translatable, and the supported languages.
[**translations_save**](TranslationsApi.md#translations_save) | **PUT** /page/translations/{locale} | Create or change a translation. Only fields sent are changed; isPublished adds it to the language switcher.
[**translations_set_default**](TranslationsApi.md#translations_set_default) | **PUT** /page/locale | Set the language the main page is written in.



## translations_delete

> serde_json::Value translations_delete(locale)
Delete a translation.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**locale** | **String** |  | [required] |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## translations_list

> models::PagesList200Response translations_list()
The main page’s language, its translations, which settings of each block are translatable, and the supported languages.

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


## translations_save

> serde_json::Value translations_save(locale, translations_save_request)
Create or change a translation. Only fields sent are changed; isPublished adds it to the language switcher.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**locale** | **String** |  | [required] |
**translations_save_request** | [**TranslationsSaveRequest**](TranslationsSaveRequest.md) |  | [required] |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## translations_set_default

> serde_json::Value translations_set_default(translations_set_default_request)
Set the language the main page is written in.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**translations_set_default_request** | [**TranslationsSetDefaultRequest**](TranslationsSetDefaultRequest.md) |  | [required] |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

