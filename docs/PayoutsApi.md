# \PayoutsApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**payouts_get**](PayoutsApi.md#payouts_get) | **GET** /payouts | Whether the creator can take payments, and through what. Read only, always.
[**payouts_paypal_disconnect**](PayoutsApi.md#payouts_paypal_disconnect) | **DELETE** /payouts/paypal | Stop taking PayPal payments. Personal API keys only.
[**payouts_paypal_onboarding**](PayoutsApi.md#payouts_paypal_onboarding) | **POST** /payouts/paypal/onboarding | A PayPal onboarding link to take PayPal payments. Open it in a browser. Personal API keys only.
[**payouts_refresh**](PayoutsApi.md#payouts_refresh) | **POST** /payouts/refresh | Re-read payout status from Stripe and PayPal, then read it with payouts.get. Changes nothing else.
[**payouts_stripe_dashboard**](PayoutsApi.md#payouts_stripe_dashboard) | **POST** /payouts/stripe/dashboard-link | A one-time sign-in link to the creator’s Stripe Express dashboard. Personal API keys only.
[**payouts_stripe_onboarding**](PayoutsApi.md#payouts_stripe_onboarding) | **POST** /payouts/stripe/onboarding | A one-time Stripe onboarding link to set up or finish card payouts. Open it in a browser. Personal API keys only.



## payouts_get

> serde_json::Value payouts_get()
Whether the creator can take payments, and through what. Read only, always.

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


## payouts_paypal_disconnect

> serde_json::Value payouts_paypal_disconnect(idempotency_key)
Stop taking PayPal payments. Personal API keys only.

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


## payouts_paypal_onboarding

> models::PayoutsStripeOnboarding200Response payouts_paypal_onboarding(idempotency_key)
A PayPal onboarding link to take PayPal payments. Open it in a browser. Personal API keys only.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**models::PayoutsStripeOnboarding200Response**](payouts_stripe_onboarding_200_response.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## payouts_refresh

> serde_json::Value payouts_refresh(idempotency_key)
Re-read payout status from Stripe and PayPal, then read it with payouts.get. Changes nothing else.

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


## payouts_stripe_dashboard

> models::PayoutsStripeOnboarding200Response payouts_stripe_dashboard(idempotency_key)
A one-time sign-in link to the creator’s Stripe Express dashboard. Personal API keys only.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**models::PayoutsStripeOnboarding200Response**](payouts_stripe_onboarding_200_response.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## payouts_stripe_onboarding

> models::PayoutsStripeOnboarding200Response payouts_stripe_onboarding(idempotency_key)
A one-time Stripe onboarding link to set up or finish card payouts. Open it in a browser. Personal API keys only.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**models::PayoutsStripeOnboarding200Response**](payouts_stripe_onboarding_200_response.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

