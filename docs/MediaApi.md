# \MediaApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**media_fonts**](MediaApi.md#media_fonts) | **POST** /media/fonts | Upload a custom font (Pro; multipart part \"file\"; WOFF2, WOFF, TTF or OTF, ≤2 MB; 10 font uploads an hour; rebuilt and stored as WOFF2). Use the url in theme.typography.customFonts.
[**media_upload**](MediaApi.md#media_upload) | **POST** /media | Upload an image or SVG icon (multipart, part \"file\"; images ≤8 MB, SVG ≤100 KB, sanitised) and get a URL for product images or block settings.
[**media_videos**](MediaApi.md#media_videos) | **POST** /media/videos | Upload a video (Pro) for a video background or block: multipart part \"file\", or the raw bytes with Content-Type: video/mp4|video/webm|video/quicktime and options in the query (≤200 MB either way, streamed to disk; 10 video uploads an hour). MP4, MOV or WebM in; out comes a web-ready H.264 MP4 (faststart, longest side `width`, default 720) and a WebP poster. Optional start, duration (≤120 s), mute.



## media_fonts

> serde_json::Value media_fonts(file, idempotency_key, family)
Upload a custom font (Pro; multipart part \"file\"; WOFF2, WOFF, TTF or OTF, ≤2 MB; 10 font uploads an hour; rebuilt and stored as WOFF2). Use the url in theme.typography.customFonts.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**file** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |
**family** | Option<**String**> | Echoed back, for customFonts. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## media_upload

> serde_json::Value media_upload(file, idempotency_key)
Upload an image or SVG icon (multipart, part \"file\"; images ≤8 MB, SVG ≤100 KB, sanitised) and get a URL for product images or block settings.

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


## media_videos

> serde_json::Value media_videos(file, idempotency_key, width, start, duration, mute)
Upload a video (Pro) for a video background or block: multipart part \"file\", or the raw bytes with Content-Type: video/mp4|video/webm|video/quicktime and options in the query (≤200 MB either way, streamed to disk; 10 video uploads an hour). MP4, MOV or WebM in; out comes a web-ready H.264 MP4 (faststart, longest side `width`, default 720) and a WebP poster. Optional start, duration (≤120 s), mute.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**file** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |
**width** | Option<**i32**> | Longest side of the output in px (default 720). |  |
**start** | Option<**f64**> | Seconds to skip from the start. |  |
**duration** | Option<**f64**> | Seconds to keep (max 120). |  |
**mute** | Option<**bool**> | Drop the audio track. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

