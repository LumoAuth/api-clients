# \AdminActionRecordsApi

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**admin_action_records_export**](AdminActionRecordsApi.md#admin_action_records_export) | **GET** /orgs/{orgId}/api/v1/admin/action-records/export | Export the action records of one task or one trace as a signed file
[**admin_action_records_get**](AdminActionRecordsApi.md#admin_action_records_get) | **GET** /orgs/{orgId}/api/v1/admin/action-records/{recordId} | Get one action with the records that continue it
[**admin_action_records_list**](AdminActionRecordsApi.md#admin_action_records_list) | **GET** /orgs/{orgId}/api/v1/admin/action-records | List action records



## admin_action_records_export

> models::AdminActionRecordsExportResponse admin_action_records_export(org_id, task_id, trace_id)
Export the action records of one task or one trace as a signed file

Returns a JSON file with the records in chain order, each with its own signature, a signed manifest that binds the set, and the public keys. The file verifies offline. Give taskId, traceId or both. At most 2,000 records; a larger selection is refused. The export is written to the audit log.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**task_id** | Option<**String**> |  |  |
**trace_id** | Option<**String**> |  |  |

### Return type

[**models::AdminActionRecordsExportResponse**](AdminActionRecordsExportResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_action_records_get

> models::AdminActionRecordsGetResponse admin_action_records_get(org_id, record_id)
Get one action with the records that continue it

The decision record, and under `related` the records that refer to it with `ref`. For the request of an approval or of a just-in-time permission these are the answer, the token and each use of the grant. For a decision or a use they are the tool calls that the agent or an MCP server reported afterwards.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**record_id** | **String** |  | [required] |

### Return type

[**models::AdminActionRecordsGetResponse**](AdminActionRecordsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_action_records_list

> models::AdminActionRecordsListResponse admin_action_records_list(org_id, agent_id, event, result, kind, trace_id, task_id, grant_id, from, to, limit, before)
List action records

Newest first. Page with `before`: pass the `seq` of the last record of a page to get the next older page.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**agent_id** | Option<**String**> |  |  |
**event** | Option<**String**> |  |  |
**result** | Option<**String**> |  |  |
**kind** | Option<**String**> | decision: LumoAuth decided. report: an agent told LumoAuth afterwards. |  |
**trace_id** | Option<**String**> | The 32 hexadecimal characters of the W3C trace id. |  |
**task_id** | Option<**String**> |  |  |
**grant_id** | Option<**String**> | The `grantId` of a record: every record of that just-in-time request or approval (the request, the answer, the token, each use and the reported tool calls). |  |
**from** | Option<**String**> |  |  |
**to** | Option<**String**> |  |  |
**limit** | Option<**i32**> |  |  |[default to 50]
**before** | Option<**i32**> | Only records with a lower seq. |  |

### Return type

[**models::AdminActionRecordsListResponse**](AdminActionRecordsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

