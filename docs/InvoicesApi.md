# \InvoicesApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**invoices_create**](InvoicesApi.md#invoices_create) | **POST** /invoices | Create a one-line draft invoice.
[**invoices_delete**](InvoicesApi.md#invoices_delete) | **DELETE** /invoices/{invoiceId} | Delete a draft invoice. Anything sent is voided instead, so numbering stays continuous.
[**invoices_get**](InvoicesApi.md#invoices_get) | **GET** /invoices/{invoiceId} | One invoice in full: client, lines, tax, totals and dates.
[**invoices_list**](InvoicesApi.md#invoices_list) | **GET** /invoices | Invoices sent, and whether they were paid.
[**invoices_replace**](InvoicesApi.md#invoices_replace) | **PUT** /invoices/{invoiceId} | Rewrite a draft or sent invoice: client, lines, tax, notes, due date. Paid and void ones are fixed.
[**invoices_send**](InvoicesApi.md#invoices_send) | **POST** /invoices/{invoiceId}/send | Mark an invoice sent and email the client its link.
[**invoices_update**](InvoicesApi.md#invoices_update) | **PATCH** /invoices/{invoiceId} | Mark an invoice paid or void.



## invoices_create

> serde_json::Value invoices_create(invoices_create_request, idempotency_key)
Create a one-line draft invoice.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**invoices_create_request** | [**InvoicesCreateRequest**](InvoicesCreateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## invoices_delete

> serde_json::Value invoices_delete(invoice_id, idempotency_key)
Delete a draft invoice. Anything sent is voided instead, so numbering stays continuous.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**invoice_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## invoices_get

> serde_json::Value invoices_get(invoice_id)
One invoice in full: client, lines, tax, totals and dates.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**invoice_id** | **String** |  | [required] |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## invoices_list

> models::PagesList200Response invoices_list()
Invoices sent, and whether they were paid.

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


## invoices_replace

> serde_json::Value invoices_replace(invoice_id, invoices_replace_request, idempotency_key)
Rewrite a draft or sent invoice: client, lines, tax, notes, due date. Paid and void ones are fixed.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**invoice_id** | **String** |  | [required] |
**invoices_replace_request** | [**InvoicesReplaceRequest**](InvoicesReplaceRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## invoices_send

> serde_json::Value invoices_send(invoice_id, idempotency_key)
Mark an invoice sent and email the client its link.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**invoice_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## invoices_update

> serde_json::Value invoices_update(invoice_id, invoices_update_request, idempotency_key)
Mark an invoice paid or void.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**invoice_id** | **String** |  | [required] |
**invoices_update_request** | [**InvoicesUpdateRequest**](InvoicesUpdateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

