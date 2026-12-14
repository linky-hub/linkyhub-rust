# \LicensesApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**licenses_list**](LicensesApi.md#licenses_list) | **GET** /licenses | License keys issued for orders, newest first (100 at most). Filter by orderId.
[**licenses_revoke**](LicensesApi.md#licenses_revoke) | **POST** /licenses/{licenseId}/revoke | Revoke a license key: checks through /api/licenses then answer revoked.



## licenses_list

> models::PagesList200Response licenses_list(order_id)
License keys issued for orders, newest first (100 at most). Filter by orderId.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**order_id** | Option<**String**> |  |  |

### Return type

[**models::PagesList200Response**](pages_list_200_response.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## licenses_revoke

> serde_json::Value licenses_revoke(license_id, idempotency_key)
Revoke a license key: checks through /api/licenses then answer revoked.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**license_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

