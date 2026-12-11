# \BookingsApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**bookings_availability_get**](BookingsApi.md#bookings_availability_get) | **GET** /bookings/availability | The weekly windows booking blocks draw their slots from.
[**bookings_availability_set**](BookingsApi.md#bookings_availability_set) | **PUT** /bookings/availability | Replace the weekly availability. Minutes count from midnight in each rule’s time zone.
[**bookings_list**](BookingsApi.md#bookings_list) | **GET** /bookings | Upcoming and past bookings. Attendee details only with orders:read_customer.



## bookings_availability_get

> serde_json::Value bookings_availability_get()
The weekly windows booking blocks draw their slots from.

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


## bookings_availability_set

> serde_json::Value bookings_availability_set(bookings_availability_set_request, idempotency_key)
Replace the weekly availability. Minutes count from midnight in each rule’s time zone.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**bookings_availability_set_request** | [**BookingsAvailabilitySetRequest**](BookingsAvailabilitySetRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## bookings_list

> models::PagesList200Response bookings_list(since)
Upcoming and past bookings. Attendee details only with orders:read_customer.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**since** | Option<**String**> |  |  |

### Return type

[**models::PagesList200Response**](pages_list_200_response.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

