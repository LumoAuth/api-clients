# LumoAuthApiClient::AdminActionRecordsApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
| ------ | ------------ | ----------- |
| [**admin_action_records_export**](AdminActionRecordsApi.md#admin_action_records_export) | **GET** /orgs/{orgId}/api/v1/admin/action-records/export | Export the action records of one task or one trace as a signed file |
| [**admin_action_records_get**](AdminActionRecordsApi.md#admin_action_records_get) | **GET** /orgs/{orgId}/api/v1/admin/action-records/{recordId} | Get one action with the records that continue it |
| [**admin_action_records_list**](AdminActionRecordsApi.md#admin_action_records_list) | **GET** /orgs/{orgId}/api/v1/admin/action-records | List action records |


## admin_action_records_export

> <AdminActionRecordsExportResponse> admin_action_records_export(org_id, opts)

Export the action records of one task or one trace as a signed file

Returns a JSON file with the records in chain order, each with its own signature, a signed manifest that binds the set, and the public keys. The file verifies offline. Give taskId, traceId or both. At most 2,000 records; a larger selection is refused. The export is written to the audit log.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure API key authorization: ApiKeyAuth
  config.api_key['X-API-Key'] = 'YOUR API KEY'
  # Uncomment the following line to set a prefix for the API key, e.g. 'Bearer' (defaults to nil)
  # config.api_key_prefix['X-API-Key'] = 'Bearer'

  # Configure Bearer authorization (JWT): BearerAuth
  config.access_token = 'YOUR_BEARER_TOKEN'
end

api_instance = LumoAuthApiClient::AdminActionRecordsApi.new
org_id = 'org_id_example' # String | 
opts = {
  task_id: 'task_id_example', # String | 
  trace_id: 'trace_id_example' # String | 
}

begin
  # Export the action records of one task or one trace as a signed file
  result = api_instance.admin_action_records_export(org_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminActionRecordsApi->admin_action_records_export: #{e}"
end
```

#### Using the admin_action_records_export_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminActionRecordsExportResponse>, Integer, Hash)> admin_action_records_export_with_http_info(org_id, opts)

```ruby
begin
  # Export the action records of one task or one trace as a signed file
  data, status_code, headers = api_instance.admin_action_records_export_with_http_info(org_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminActionRecordsExportResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminActionRecordsApi->admin_action_records_export_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **task_id** | **String** |  | [optional] |
| **trace_id** | **String** |  | [optional] |

### Return type

[**AdminActionRecordsExportResponse**](AdminActionRecordsExportResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_action_records_get

> <AdminActionRecordsGetResponse> admin_action_records_get(org_id, record_id)

Get one action with the records that continue it

The decision record, and under `related` the records that refer to it with `ref`. For the request of an approval or of a just-in-time permission these are the answer, the token and each use of the grant. For a decision or a use they are the tool calls that the agent or an MCP server reported afterwards.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure API key authorization: ApiKeyAuth
  config.api_key['X-API-Key'] = 'YOUR API KEY'
  # Uncomment the following line to set a prefix for the API key, e.g. 'Bearer' (defaults to nil)
  # config.api_key_prefix['X-API-Key'] = 'Bearer'

  # Configure Bearer authorization (JWT): BearerAuth
  config.access_token = 'YOUR_BEARER_TOKEN'
end

api_instance = LumoAuthApiClient::AdminActionRecordsApi.new
org_id = 'org_id_example' # String | 
record_id = 'record_id_example' # String | 

begin
  # Get one action with the records that continue it
  result = api_instance.admin_action_records_get(org_id, record_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminActionRecordsApi->admin_action_records_get: #{e}"
end
```

#### Using the admin_action_records_get_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminActionRecordsGetResponse>, Integer, Hash)> admin_action_records_get_with_http_info(org_id, record_id)

```ruby
begin
  # Get one action with the records that continue it
  data, status_code, headers = api_instance.admin_action_records_get_with_http_info(org_id, record_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminActionRecordsGetResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminActionRecordsApi->admin_action_records_get_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **record_id** | **String** |  |  |

### Return type

[**AdminActionRecordsGetResponse**](AdminActionRecordsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_action_records_list

> <AdminActionRecordsListResponse> admin_action_records_list(org_id, opts)

List action records

Newest first. Page with `before`: pass the `seq` of the last record of a page to get the next older page.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure API key authorization: ApiKeyAuth
  config.api_key['X-API-Key'] = 'YOUR API KEY'
  # Uncomment the following line to set a prefix for the API key, e.g. 'Bearer' (defaults to nil)
  # config.api_key_prefix['X-API-Key'] = 'Bearer'

  # Configure Bearer authorization (JWT): BearerAuth
  config.access_token = 'YOUR_BEARER_TOKEN'
end

api_instance = LumoAuthApiClient::AdminActionRecordsApi.new
org_id = 'org_id_example' # String | 
opts = {
  agent_id: 'agent_id_example', # String | 
  event: 'token.issued', # String | 
  result: 'issued', # String | 
  kind: 'decision', # String | decision: LumoAuth decided. report: an agent told LumoAuth afterwards.
  trace_id: 'trace_id_example', # String | The 32 hexadecimal characters of the W3C trace id.
  task_id: 'task_id_example', # String | 
  grant_id: 'approval:57', # String | The `grantId` of a record: every record of that just-in-time request or approval (the request, the answer, the token, each use and the reported tool calls).
  from: Time.parse('2013-10-20T19:20:30+01:00'), # Time | 
  to: Time.parse('2013-10-20T19:20:30+01:00'), # Time | 
  limit: 56, # Integer | 
  before: 56 # Integer | Only records with a lower seq.
}

begin
  # List action records
  result = api_instance.admin_action_records_list(org_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminActionRecordsApi->admin_action_records_list: #{e}"
end
```

#### Using the admin_action_records_list_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminActionRecordsListResponse>, Integer, Hash)> admin_action_records_list_with_http_info(org_id, opts)

```ruby
begin
  # List action records
  data, status_code, headers = api_instance.admin_action_records_list_with_http_info(org_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminActionRecordsListResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminActionRecordsApi->admin_action_records_list_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **agent_id** | **String** |  | [optional] |
| **event** | **String** |  | [optional] |
| **result** | **String** |  | [optional] |
| **kind** | **String** | decision: LumoAuth decided. report: an agent told LumoAuth afterwards. | [optional] |
| **trace_id** | **String** | The 32 hexadecimal characters of the W3C trace id. | [optional] |
| **task_id** | **String** |  | [optional] |
| **grant_id** | **String** | The &#x60;grantId&#x60; of a record: every record of that just-in-time request or approval (the request, the answer, the token, each use and the reported tool calls). | [optional] |
| **from** | **Time** |  | [optional] |
| **to** | **Time** |  | [optional] |
| **limit** | **Integer** |  | [optional][default to 50] |
| **before** | **Integer** | Only records with a lower seq. | [optional] |

### Return type

[**AdminActionRecordsListResponse**](AdminActionRecordsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

