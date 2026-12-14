# \FormsApi

All URIs are relative to *https://linkyhub.net/api/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**forms_list**](FormsApi.md#forms_list) | **GET** /forms | FORM blocks on the creator’s pages, each with its number of saved answers.
[**forms_submissions_answer**](FormsApi.md#forms_submissions_answer) | **POST** /form-submissions/{submissionId}/answer | Answer a question sent through an ASK block. Emails the asker the first time when the block has emailAnswers on; public shows it under the block when publishAnswers is on. Answering a paid question (paid.enabled) stops its auto-refund clock.
[**forms_submissions_delete**](FormsApi.md#forms_submissions_delete) | **DELETE** /form-submissions/{submissionId} | Delete one saved form answer.
[**forms_submissions_list**](FormsApi.md#forms_submissions_list) | **GET** /forms/{blockId}/submissions | Answers saved by a FORM block, newest first. data holds each answer keyed by field label.



## forms_list

> models::PagesList200Response forms_list()
FORM blocks on the creator’s pages, each with its number of saved answers.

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


## forms_submissions_answer

> serde_json::Value forms_submissions_answer(submission_id, forms_submissions_answer_request, idempotency_key)
Answer a question sent through an ASK block. Emails the asker the first time when the block has emailAnswers on; public shows it under the block when publishAnswers is on. Answering a paid question (paid.enabled) stops its auto-refund clock.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**submission_id** | **String** |  | [required] |
**forms_submissions_answer_request** | [**FormsSubmissionsAnswerRequest**](FormsSubmissionsAnswerRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## forms_submissions_delete

> serde_json::Value forms_submissions_delete(submission_id, idempotency_key)
Delete one saved form answer.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**submission_id** | **String** |  | [required] |
**idempotency_key** | Option<**String**> | A unique key per action (a UUID). A retry with the same key returns the first response (header `idempotent-replayed: true`) instead of running again; with a different request, a 409. Kept 24 hours. |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## forms_submissions_list

> models::PagesList200Response forms_submissions_list(block_id, limit, cursor)
Answers saved by a FORM block, newest first. data holds each answer keyed by field label.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**block_id** | **String** |  | [required] |
**limit** | Option<**i32**> |  |  |
**cursor** | Option<**String**> |  |  |

### Return type

[**models::PagesList200Response**](pages_list_200_response.md)

### Authorization

[personalKey](../README.md#personalKey), [atlas](../README.md#atlas)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

