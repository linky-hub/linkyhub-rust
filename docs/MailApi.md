# \MailApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**mail_connect**](MailApi.md#mail_connect) | **POST** /mail/connections | Connect the creator’s own email or SMS provider (paid plans). Credentials go to the provider gateway and are never stored by Linky Hub.
[**mail_disconnect**](MailApi.md#mail_disconnect) | **DELETE** /mail/connections/{channel} | Disconnect the email or SMS provider.
[**mail_domain_delete**](MailApi.md#mail_domain_delete) | **DELETE** /mail/sending-domain | Stop sending from your own domain.
[**mail_domain_set**](MailApi.md#mail_domain_set) | **PUT** /mail/sending-domain | Send from your own address. Returns the DNS records to add; then call mail.domain.verify.
[**mail_domain_verify**](MailApi.md#mail_domain_verify) | **POST** /mail/sending-domain/verify | Check the sending domain’s DNS records now.
[**mail_get**](MailApi.md#mail_get) | **GET** /mail | The connected email and SMS providers, their health, the sending domain and its DNS records, and the postal address.
[**mail_postal_address_set**](MailApi.md#mail_postal_address_set) | **PUT** /mail/postal-address | The postal address printed in every email footer, as anti-spam law requires.
[**mail_providers**](MailApi.md#mail_providers) | **GET** /mail/providers | Provider kinds that can be connected, per channel, with the credential fields each needs.
[**mail_resume**](MailApi.md#mail_resume) | **POST** /mail/resume | Resume sending after a pause for bounce or complaint rates, once the cause is fixed.



## mail_connect

> serde_json::Value mail_connect(mail_connect_request, idempotency_key)
Connect the creator’s own email or SMS provider (paid plans). Credentials go to the provider gateway and are never stored by Linky Hub.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**mail_connect_request** | [**MailConnectRequest**](MailConnectRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## mail_disconnect

> serde_json::Value mail_disconnect(channel, idempotency_key)
Disconnect the email or SMS provider.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**channel** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## mail_domain_delete

> serde_json::Value mail_domain_delete(idempotency_key)
Stop sending from your own domain.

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


## mail_domain_set

> serde_json::Value mail_domain_set(mail_domain_set_request, idempotency_key)
Send from your own address. Returns the DNS records to add; then call mail.domain.verify.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**mail_domain_set_request** | [**MailDomainSetRequest**](MailDomainSetRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## mail_domain_verify

> serde_json::Value mail_domain_verify(idempotency_key)
Check the sending domain’s DNS records now.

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


## mail_get

> serde_json::Value mail_get()
The connected email and SMS providers, their health, the sending domain and its DNS records, and the postal address.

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


## mail_postal_address_set

> serde_json::Value mail_postal_address_set(mail_postal_address_set_request, idempotency_key)
The postal address printed in every email footer, as anti-spam law requires.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**mail_postal_address_set_request** | [**MailPostalAddressSetRequest**](MailPostalAddressSetRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## mail_providers

> serde_json::Value mail_providers()
Provider kinds that can be connected, per channel, with the credential fields each needs.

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


## mail_resume

> serde_json::Value mail_resume(idempotency_key)
Resume sending after a pause for bounce or complaint rates, once the cause is fixed.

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

