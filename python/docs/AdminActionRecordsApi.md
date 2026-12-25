# lumoauth_api_client.AdminActionRecordsApi

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**admin_action_records_export**](AdminActionRecordsApi.md#admin_action_records_export) | **GET** /orgs/{orgId}/api/v1/admin/action-records/export | Export the action records of one task or one trace as a signed file
[**admin_action_records_get**](AdminActionRecordsApi.md#admin_action_records_get) | **GET** /orgs/{orgId}/api/v1/admin/action-records/{recordId} | Get one action with the records that continue it
[**admin_action_records_list**](AdminActionRecordsApi.md#admin_action_records_list) | **GET** /orgs/{orgId}/api/v1/admin/action-records | List action records


# **admin_action_records_export**
> AdminActionRecordsExportResponse admin_action_records_export(org_id, task_id=task_id, trace_id=trace_id)

Export the action records of one task or one trace as a signed file

Returns a JSON file with the records in chain order, each with its own signature, a signed manifest that binds the set, and the public keys. The file verifies offline. Give taskId, traceId or both. At most 2,000 records; a larger selection is refused. The export is written to the audit log.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_action_records_export_response import AdminActionRecordsExportResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure API key authorization: ApiKeyAuth
configuration.api_key['ApiKeyAuth'] = os.environ["API_KEY"]

# Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
# configuration.api_key_prefix['ApiKeyAuth'] = 'Bearer'

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.AdminActionRecordsApi(api_client)
    org_id = 'org_id_example' # str | 
    task_id = 'task_id_example' # str |  (optional)
    trace_id = 'trace_id_example' # str |  (optional)

    try:
        # Export the action records of one task or one trace as a signed file
        api_response = api_instance.admin_action_records_export(org_id, task_id=task_id, trace_id=trace_id)
        print("The response of AdminActionRecordsApi->admin_action_records_export:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminActionRecordsApi->admin_action_records_export: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **task_id** | **str**|  | [optional] 
 **trace_id** | **str**|  | [optional] 

### Return type

[**AdminActionRecordsExportResponse**](AdminActionRecordsExportResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The export file. |  -  |
**400** | Neither taskId nor traceId was given, a value is not valid, or the selection holds more than 2,000 records. |  -  |
**404** | No record matches. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_action_records_get**
> AdminActionRecordsGetResponse admin_action_records_get(org_id, record_id)

Get one action with the records that continue it

The decision record, and under `related` the records that refer to it with `ref`. For the request of an approval or of a just-in-time permission these are the answer, the token and each use of the grant. For a decision or a use they are the tool calls that the agent or an MCP server reported afterwards.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_action_records_get_response import AdminActionRecordsGetResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure API key authorization: ApiKeyAuth
configuration.api_key['ApiKeyAuth'] = os.environ["API_KEY"]

# Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
# configuration.api_key_prefix['ApiKeyAuth'] = 'Bearer'

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.AdminActionRecordsApi(api_client)
    org_id = 'org_id_example' # str | 
    record_id = 'record_id_example' # str | 

    try:
        # Get one action with the records that continue it
        api_response = api_instance.admin_action_records_get(org_id, record_id)
        print("The response of AdminActionRecordsApi->admin_action_records_get:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminActionRecordsApi->admin_action_records_get: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **record_id** | **str**|  | 

### Return type

[**AdminActionRecordsGetResponse**](AdminActionRecordsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The action |  -  |
**404** | Unknown record, or a record past the audit retention period. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_action_records_list**
> AdminActionRecordsListResponse admin_action_records_list(org_id, agent_id=agent_id, event=event, result=result, kind=kind, trace_id=trace_id, task_id=task_id, grant_id=grant_id, var_from=var_from, to=to, limit=limit, before=before)

List action records

Newest first. Page with `before`: pass the `seq` of the last record of a page to get the next older page.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_action_records_list_response import AdminActionRecordsListResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure API key authorization: ApiKeyAuth
configuration.api_key['ApiKeyAuth'] = os.environ["API_KEY"]

# Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
# configuration.api_key_prefix['ApiKeyAuth'] = 'Bearer'

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.AdminActionRecordsApi(api_client)
    org_id = 'org_id_example' # str | 
    agent_id = 'agent_id_example' # str |  (optional)
    event = 'event_example' # str |  (optional)
    result = 'result_example' # str |  (optional)
    kind = 'kind_example' # str | decision: LumoAuth decided. report: an agent told LumoAuth afterwards. (optional)
    trace_id = 'trace_id_example' # str | The 32 hexadecimal characters of the W3C trace id. (optional)
    task_id = 'task_id_example' # str |  (optional)
    grant_id = 'approval:57' # str | The `grantId` of a record: every record of that just-in-time request or approval (the request, the answer, the token, each use and the reported tool calls). (optional)
    var_from = '2013-10-20T19:20:30+01:00' # datetime |  (optional)
    to = '2013-10-20T19:20:30+01:00' # datetime |  (optional)
    limit = 50 # int |  (optional) (default to 50)
    before = 56 # int | Only records with a lower seq. (optional)

    try:
        # List action records
        api_response = api_instance.admin_action_records_list(org_id, agent_id=agent_id, event=event, result=result, kind=kind, trace_id=trace_id, task_id=task_id, grant_id=grant_id, var_from=var_from, to=to, limit=limit, before=before)
        print("The response of AdminActionRecordsApi->admin_action_records_list:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminActionRecordsApi->admin_action_records_list: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **agent_id** | **str**|  | [optional] 
 **event** | **str**|  | [optional] 
 **result** | **str**|  | [optional] 
 **kind** | **str**| decision: LumoAuth decided. report: an agent told LumoAuth afterwards. | [optional] 
 **trace_id** | **str**| The 32 hexadecimal characters of the W3C trace id. | [optional] 
 **task_id** | **str**|  | [optional] 
 **grant_id** | **str**| The &#x60;grantId&#x60; of a record: every record of that just-in-time request or approval (the request, the answer, the token, each use and the reported tool calls). | [optional] 
 **var_from** | **datetime**|  | [optional] 
 **to** | **datetime**|  | [optional] 
 **limit** | **int**|  | [optional] [default to 50]
 **before** | **int**| Only records with a lower seq. | [optional] 

### Return type

[**AdminActionRecordsListResponse**](AdminActionRecordsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Action records |  -  |
**400** | A filter value is not valid (the message names it). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

