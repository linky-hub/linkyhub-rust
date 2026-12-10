# \RegistrationsApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**registrations_attendance**](RegistrationsApi.md#registrations_attendance) | **PUT** /registrations/{registrationId}/attendance | Check someone in at the door, or undo it.



## registrations_attendance

> serde_json::Value registrations_attendance(registration_id, registrations_attendance_request)
Check someone in at the door, or undo it.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**registration_id** | **String** |  | [required] |
**registrations_attendance_request** | [**RegistrationsAttendanceRequest**](RegistrationsAttendanceRequest.md) |  | [required] |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

