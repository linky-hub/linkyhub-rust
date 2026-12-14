# \AnalyticsApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**analytics_earnings**](AnalyticsApi.md#analytics_earnings) | **GET** /analytics/earnings | The blocks that earned over a range, richest first, with revenue per click.
[**analytics_export**](AnalyticsApi.md#analytics_export) | **GET** /analytics/export | The analytics screen as CSV, clamped to the plan’s retention like the dashboard download.
[**analytics_get**](AnalyticsApi.md#analytics_get) | **GET** /analytics | Views, visitors and clicks for the main page over a range, with breakdowns. Aggregates only, never visitors.
[**analytics_link**](AnalyticsApi.md#analytics_link) | **GET** /analytics/links/{linkId} | One page link over a range: daily clicks against page views (CTR), and clicks by country, device, source and campaign.



## analytics_earnings

> serde_json::Value analytics_earnings(range)
The blocks that earned over a range, richest first, with revenue per click.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**range** | Option<**String**> |  |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## analytics_export

> serde_json::Value analytics_export(range)
The analytics screen as CSV, clamped to the plan’s retention like the dashboard download.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**range** | Option<**String**> |  |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## analytics_get

> serde_json::Value analytics_get(range)
Views, visitors and clicks for the main page over a range, with breakdowns. Aggregates only, never visitors.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**range** | Option<**String**> |  |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## analytics_link

> serde_json::Value analytics_link(link_id, range)
One page link over a range: daily clicks against page views (CTR), and clicks by country, device, source and campaign.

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

