# \DefaultApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**webhook_event_registration**](DefaultApi.md#webhook_event_registration) | **POST** /event.registration | Delivered by Atlas as `event.registration` to apps granted events:read.
[**webhook_inventory_low**](DefaultApi.md#webhook_inventory_low) | **POST** /inventory.low | Delivered by Atlas as `inventory.low` to apps granted products:read.
[**webhook_link_clicked**](DefaultApi.md#webhook_link_clicked) | **POST** /link.clicked | Delivered by Atlas as `link.clicked` to apps granted analytics:read.
[**webhook_order_fulfilled**](DefaultApi.md#webhook_order_fulfilled) | **POST** /order.fulfilled | Delivered by Atlas as `order.fulfilled` to apps granted orders:read.
[**webhook_order_paid**](DefaultApi.md#webhook_order_paid) | **POST** /order.paid | Delivered by Atlas as `order.paid` to apps granted orders:read.
[**webhook_order_refunded**](DefaultApi.md#webhook_order_refunded) | **POST** /order.refunded | Delivered by Atlas as `order.refunded` to apps granted orders:read.
[**webhook_product_updated**](DefaultApi.md#webhook_product_updated) | **POST** /product.updated | Delivered by Atlas as `product.updated` to apps granted products:read.
[**webhook_subscriber_created**](DefaultApi.md#webhook_subscriber_created) | **POST** /subscriber.created | Delivered by Atlas as `subscriber.created` to apps granted audience:read.



## webhook_event_registration

> webhook_event_registration(webhook_order_paid_request)
Delivered by Atlas as `event.registration` to apps granted events:read.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**webhook_order_paid_request** | Option<[**WebhookOrderPaidRequest**](WebhookOrderPaidRequest.md)> |  |  |

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## webhook_inventory_low

> webhook_inventory_low(webhook_order_paid_request)
Delivered by Atlas as `inventory.low` to apps granted products:read.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**webhook_order_paid_request** | Option<[**WebhookOrderPaidRequest**](WebhookOrderPaidRequest.md)> |  |  |

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## webhook_link_clicked

> webhook_link_clicked(webhook_order_paid_request)
Delivered by Atlas as `link.clicked` to apps granted analytics:read.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**webhook_order_paid_request** | Option<[**WebhookOrderPaidRequest**](WebhookOrderPaidRequest.md)> |  |  |

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## webhook_order_fulfilled

> webhook_order_fulfilled(webhook_order_paid_request)
Delivered by Atlas as `order.fulfilled` to apps granted orders:read.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**webhook_order_paid_request** | Option<[**WebhookOrderPaidRequest**](WebhookOrderPaidRequest.md)> |  |  |

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## webhook_order_paid

> webhook_order_paid(webhook_order_paid_request)
Delivered by Atlas as `order.paid` to apps granted orders:read.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**webhook_order_paid_request** | Option<[**WebhookOrderPaidRequest**](WebhookOrderPaidRequest.md)> |  |  |

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## webhook_order_refunded

> webhook_order_refunded(webhook_order_paid_request)
Delivered by Atlas as `order.refunded` to apps granted orders:read.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**webhook_order_paid_request** | Option<[**WebhookOrderPaidRequest**](WebhookOrderPaidRequest.md)> |  |  |

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## webhook_product_updated

> webhook_product_updated(webhook_order_paid_request)
Delivered by Atlas as `product.updated` to apps granted products:read.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**webhook_order_paid_request** | Option<[**WebhookOrderPaidRequest**](WebhookOrderPaidRequest.md)> |  |  |

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## webhook_subscriber_created

> webhook_subscriber_created(webhook_order_paid_request)
Delivered by Atlas as `subscriber.created` to apps granted audience:read.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**webhook_order_paid_request** | Option<[**WebhookOrderPaidRequest**](WebhookOrderPaidRequest.md)> |  |  |

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

