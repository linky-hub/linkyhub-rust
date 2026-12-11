# \DomainsApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**domains_create**](DomainsApi.md#domains_create) | **POST** /domains | Connect a custom domain (Pro). Returns the TXT token to publish, and `connectUrl` when the domain’s DNS host supports Domain Connect (one click adds both records; else null); then call domains.verify.
[**domains_delete**](DomainsApi.md#domains_delete) | **DELETE** /domains/{domainId} | Disconnect a custom domain. The page stays at its Linky Hub address.
[**domains_list**](DomainsApi.md#domains_list) | **GET** /domains | Custom domains, their status, and the DNS records each one needs.
[**domains_verify**](DomainsApi.md#domains_verify) | **POST** /domains/{domainId}/verify | Check the domain’s TXT and CNAME records and advance its status.



## domains_create

> serde_json::Value domains_create(domains_create_request, idempotency_key)
Connect a custom domain (Pro). Returns the TXT token to publish, and `connectUrl` when the domain’s DNS host supports Domain Connect (one click adds both records; else null); then call domains.verify.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**domains_create_request** | [**DomainsCreateRequest**](DomainsCreateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## domains_delete

> serde_json::Value domains_delete(domain_id, idempotency_key)
Disconnect a custom domain. The page stays at its Linky Hub address.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**domain_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## domains_list

> models::PagesList200Response domains_list()
Custom domains, their status, and the DNS records each one needs.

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


## domains_verify

> serde_json::Value domains_verify(domain_id, idempotency_key)
Check the domain’s TXT and CNAME records and advance its status.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**domain_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

