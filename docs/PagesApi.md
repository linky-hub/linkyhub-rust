# \PagesApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**pages_apply**](PagesApi.md#pages_apply) | **POST** /pages/{pageId}/apply | Make the page match a spec in one transaction, keeping the old page as a revision (draft: true writes blocks, theme, profile and SEO to the draft and returns previewUrl and draftUpdatedAt; site and settings are live-only and come back in warnings). Applying the same spec twice changes nothing.
[**pages_apply_template**](PagesApi.md#pages_apply_template) | **POST** /pages/{pageId}/template | Replace a page’s theme and blocks with a template’s (mode full, the default), or only its design (mode themeOnly). The old page is kept as a revision.
[**pages_click_webhook_get**](PagesApi.md#pages_click_webhook_get) | **GET** /pages/{pageId}/click-webhook | The page’s outgoing click webhook: its URL, and the secret masked (null when none).
[**pages_click_webhook_rotate**](PagesApi.md#pages_click_webhook_rotate) | **POST** /pages/{pageId}/click-webhook/rotate | Replace the click webhook’s secret; the new one is returned once and the old one stops working.
[**pages_click_webhook_set**](PagesApi.md#pages_click_webhook_set) | **PUT** /pages/{pageId}/click-webhook | Send link clicks on this page to your URL, batched (POST JSON {event:\"link.clicked\", events:[{pageId, blockId, blockKey, url, referrer, country, device, ts}]}), signed Standard Webhooks style (webhook-id, webhook-timestamp, webhook-signature: v1,<base64 HMAC-SHA256 of id.timestamp.body>; reject timestamps over 5 minutes off). The body-only x-linkyhub-signature: sha256=<hex> is deprecated. A new secret is returned in full once; null url removes the webhook.
[**pages_click_webhook_test**](PagesApi.md#pages_click_webhook_test) | **POST** /pages/{pageId}/click-webhook/test | Send one sample signed link.clicked batch to the webhook now and report the HTTP status it got.
[**pages_export**](PagesApi.md#pages_export) | **GET** /pages/{pageId}/export | The live page as a spec. Blocks without a key are given one (`link-1`, …) and it is saved, so applying the export changes nothing.
[**pages_list**](PagesApi.md#pages_list) | **GET** /pages | The creator’s pages and the blocks on each, in display order.
[**pages_lock**](PagesApi.md#pages_lock) | **PUT** /pages/{pageId}/lock | Password-protect a page. Omit password to change only the hint; null removes the lock.
[**pages_main**](PagesApi.md#pages_main) | **GET** /page | The main page in editing order, with its blocks and links.
[**pages_motion**](PagesApi.md#pages_motion) | **PUT** /pages/{pageId}/motion | Page motion: level (none, subtle, full; reduced-motion visitors always get none), reveal blocks on scroll, scroll progress bar, a skippable intro, a desktop cursor (dot, ring, glow, emoji), a cursor trail and a light/dark switch. Replaces the whole set; omitted keys are off.
[**pages_plan**](PagesApi.md#pages_plan) | **POST** /pages/{pageId}/plan | What applying a spec would change, block by block (matched by key), without changing anything. 422 lists every invalid path.
[**pages_publish**](PagesApi.md#pages_publish) | **POST** /pages/{pageId}/publish | Put a page on the public internet.
[**pages_render**](PagesApi.md#pages_render) | **GET** /pages/{pageId}/render | The page as an image (PNG or WebP bytes; over MCP, image content): draft or live, at a viewport width, full height or cropped, light or dark. A still frame: no motion, animated backgrounds as a representative frame, embeds as their poster. Rendered server-side without a browser; cached for a day per page version and parameters. Rate-limited on cache misses.
[**pages_responsive**](PagesApi.md#pages_responsive) | **PUT** /pages/{pageId}/responsive | Theme per device (mobile < 768px ≤ desktop): a different background (type, colour, image, video, config), type scale (nameSize, bodySize, buttonSize, headingSize, bioSize, captionSize, headingWeight, headingLetterSpacing, lineHeight, letterSpacing) and content maxWidth. Replaces the whole overlay; {} clears it. Applied with CSS, so cached pages are right on first paint.
[**pages_settings**](PagesApi.md#pages_settings) | **GET** /pages/{pageId}/settings | A page’s search title and description, custom CSS, branding, password lock and per-block audiences.
[**pages_theme**](PagesApi.md#pages_theme) | **PUT** /pages/{pageId}/theme | Replace a page’s theme: layout, colours, background and font, as pages.main returns it.
[**pages_unpublish**](PagesApi.md#pages_unpublish) | **POST** /pages/{pageId}/unpublish | Take a page offline.
[**pages_update**](PagesApi.md#pages_update) | **PATCH** /pages/{pageId} | Change a page’s search title, description and share image (ogImageUrl), link defaults (rel/SEO, direct vs tracked routing, UTM template), custom CSS (Pro), or hide Linky Hub branding (Pro).



## pages_apply

> serde_json::Value pages_apply(page_id, pages_apply_request, idempotency_key)
Make the page match a spec in one transaction, keeping the old page as a revision (draft: true writes blocks, theme, profile and SEO to the draft and returns previewUrl and draftUpdatedAt; site and settings are live-only and come back in warnings). Applying the same spec twice changes nothing.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**pages_apply_request** | [**PagesApplyRequest**](PagesApplyRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## pages_apply_template

> serde_json::Value pages_apply_template(page_id, pages_apply_template_request, idempotency_key)
Replace a page’s theme and blocks with a template’s (mode full, the default), or only its design (mode themeOnly). The old page is kept as a revision.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**pages_apply_template_request** | [**PagesApplyTemplateRequest**](PagesApplyTemplateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## pages_click_webhook_get

> serde_json::Value pages_click_webhook_get(page_id)
The page’s outgoing click webhook: its URL, and the secret masked (null when none).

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


## pages_click_webhook_rotate

> serde_json::Value pages_click_webhook_rotate(page_id, idempotency_key)
Replace the click webhook’s secret; the new one is returned once and the old one stops working.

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


## pages_click_webhook_set

> serde_json::Value pages_click_webhook_set(page_id, pages_click_webhook_set_request, idempotency_key)
Send link clicks on this page to your URL, batched (POST JSON {event:\"link.clicked\", events:[{pageId, blockId, blockKey, url, referrer, country, device, ts}]}), signed Standard Webhooks style (webhook-id, webhook-timestamp, webhook-signature: v1,<base64 HMAC-SHA256 of id.timestamp.body>; reject timestamps over 5 minutes off). The body-only x-linkyhub-signature: sha256=<hex> is deprecated. A new secret is returned in full once; null url removes the webhook.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**pages_click_webhook_set_request** | [**PagesClickWebhookSetRequest**](PagesClickWebhookSetRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## pages_click_webhook_test

> serde_json::Value pages_click_webhook_test(page_id, idempotency_key)
Send one sample signed link.clicked batch to the webhook now and report the HTTP status it got.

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


## pages_export

> serde_json::Value pages_export(page_id)
The live page as a spec. Blocks without a key are given one (`link-1`, …) and it is saved, so applying the export changes nothing.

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


## pages_list

> models::PagesList200Response pages_list()
The creator’s pages and the blocks on each, in display order.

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


## pages_lock

> serde_json::Value pages_lock(page_id, pages_lock_request, idempotency_key)
Password-protect a page. Omit password to change only the hint; null removes the lock.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**pages_lock_request** | [**PagesLockRequest**](PagesLockRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## pages_main

> serde_json::Value pages_main()
The main page in editing order, with its blocks and links.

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


## pages_motion

> serde_json::Value pages_motion(page_id, pages_motion_request, idempotency_key)
Page motion: level (none, subtle, full; reduced-motion visitors always get none), reveal blocks on scroll, scroll progress bar, a skippable intro, a desktop cursor (dot, ring, glow, emoji), a cursor trail and a light/dark switch. Replaces the whole set; omitted keys are off.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**pages_motion_request** | [**PagesMotionRequest**](PagesMotionRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## pages_plan

> serde_json::Value pages_plan(page_id, pages_plan_request, idempotency_key)
What applying a spec would change, block by block (matched by key), without changing anything. 422 lists every invalid path.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**pages_plan_request** | [**PagesPlanRequest**](PagesPlanRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## pages_publish

> serde_json::Value pages_publish(page_id, idempotency_key)
Put a page on the public internet.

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


## pages_render

> serde_json::Value pages_render(page_id, draft, width, height, scheme, format, freeze)
The page as an image (PNG or WebP bytes; over MCP, image content): draft or live, at a viewport width, full height or cropped, light or dark. A still frame: no motion, animated backgrounds as a representative frame, embeds as their poster. Rendered server-side without a browser; cached for a day per page version and parameters. Rate-limited on cache misses.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**draft** | Option<**bool**> |  |  |
**width** | Option<**i32**> |  |  |
**height** | Option<**i32**> |  |  |
**scheme** | Option<**String**> |  |  |
**format** | Option<**String**> |  |  |
**freeze** | Option<**bool**> |  |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## pages_responsive

> serde_json::Value pages_responsive(page_id, pages_responsive_request, idempotency_key)
Theme per device (mobile < 768px ≤ desktop): a different background (type, colour, image, video, config), type scale (nameSize, bodySize, buttonSize, headingSize, bioSize, captionSize, headingWeight, headingLetterSpacing, lineHeight, letterSpacing) and content maxWidth. Replaces the whole overlay; {} clears it. Applied with CSS, so cached pages are right on first paint.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**pages_responsive_request** | [**PagesResponsiveRequest**](PagesResponsiveRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## pages_settings

> serde_json::Value pages_settings(page_id)
A page’s search title and description, custom CSS, branding, password lock and per-block audiences.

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


## pages_theme

> serde_json::Value pages_theme(page_id, pages_theme_request, idempotency_key)
Replace a page’s theme: layout, colours, background and font, as pages.main returns it.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**pages_theme_request** | [**PagesThemeRequest**](PagesThemeRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## pages_unpublish

> serde_json::Value pages_unpublish(page_id, idempotency_key)
Take a page offline.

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


## pages_update

> serde_json::Value pages_update(page_id, pages_update_request, idempotency_key)
Change a page’s search title, description and share image (ogImageUrl), link defaults (rel/SEO, direct vs tracked routing, UTM template), custom CSS (Pro), or hide Linky Hub branding (Pro).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_id** | **String** |  | [required] |
**pages_update_request** | [**PagesUpdateRequest**](PagesUpdateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

