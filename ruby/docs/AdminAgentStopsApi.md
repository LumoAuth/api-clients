# LumoAuthApiClient::AdminAgentStopsApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
| ------ | ------------ | ----------- |
| [**admin_agent_stops_kill_switch_test_last**](AdminAgentStopsApi.md#admin_agent_stops_kill_switch_test_last) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops/kill-switch-test | Get the result of the last kill switch test |
| [**admin_agent_stops_kill_switch_test_run**](AdminAgentStopsApi.md#admin_agent_stops_kill_switch_test_run) | **POST** /orgs/{orgId}/api/v1/admin/agent-stops/kill-switch-test | Test the kill switch on a disposable agent |
| [**admin_agent_stops_list**](AdminAgentStopsApi.md#admin_agent_stops_list) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops | List the stops of agents |
| [**admin_agent_stops_report**](AdminAgentStopsApi.md#admin_agent_stops_report) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops/{stopId} | Get the containment report of one stop |
| [**admin_agent_stops_rules**](AdminAgentStopsApi.md#admin_agent_stops_rules) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops/rules | List the automatic stop rules |
| [**admin_agent_stops_rules_update**](AdminAgentStopsApi.md#admin_agent_stops_rules_update) | **PUT** /orgs/{orgId}/api/v1/admin/agent-stops/rules | Change automatic stop rules |


## admin_agent_stops_kill_switch_test_last

> <AdminAgentStopsKillSwitchTestLastResponse> admin_agent_stops_kill_switch_test_last(org_id)

Get the result of the last kill switch test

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

api_instance = LumoAuthApiClient::AdminAgentStopsApi.new
org_id = 'org_id_example' # String | 

begin
  # Get the result of the last kill switch test
  result = api_instance.admin_agent_stops_kill_switch_test_last(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminAgentStopsApi->admin_agent_stops_kill_switch_test_last: #{e}"
end
```

#### Using the admin_agent_stops_kill_switch_test_last_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminAgentStopsKillSwitchTestLastResponse>, Integer, Hash)> admin_agent_stops_kill_switch_test_last_with_http_info(org_id)

```ruby
begin
  # Get the result of the last kill switch test
  data, status_code, headers = api_instance.admin_agent_stops_kill_switch_test_last_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminAgentStopsKillSwitchTestLastResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminAgentStopsApi->admin_agent_stops_kill_switch_test_last_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

[**AdminAgentStopsKillSwitchTestLastResponse**](AdminAgentStopsKillSwitchTestLastResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_agent_stops_kill_switch_test_run

> <AdminAgentStopsKillSwitchTestRunResponse> admin_agent_stops_kill_switch_test_run(org_id)

Test the kill switch on a disposable agent

Creates a test agent, issues it a token, suspends it, checks that the token and the agent are refused, and deletes it. No real agent is touched. At most one test per organization per minute.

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

api_instance = LumoAuthApiClient::AdminAgentStopsApi.new
org_id = 'org_id_example' # String | 

begin
  # Test the kill switch on a disposable agent
  result = api_instance.admin_agent_stops_kill_switch_test_run(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminAgentStopsApi->admin_agent_stops_kill_switch_test_run: #{e}"
end
```

#### Using the admin_agent_stops_kill_switch_test_run_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminAgentStopsKillSwitchTestRunResponse>, Integer, Hash)> admin_agent_stops_kill_switch_test_run_with_http_info(org_id)

```ruby
begin
  # Test the kill switch on a disposable agent
  data, status_code, headers = api_instance.admin_agent_stops_kill_switch_test_run_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminAgentStopsKillSwitchTestRunResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminAgentStopsApi->admin_agent_stops_kill_switch_test_run_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

[**AdminAgentStopsKillSwitchTestRunResponse**](AdminAgentStopsKillSwitchTestRunResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_agent_stops_list

> <AdminAgentStopsListResponse> admin_agent_stops_list(org_id, opts)

List the stops of agents

Newest first: every use of the kill switch, every automatic stop and every deletion. Kill switch tests are left out unless an agent id of a test agent is given.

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

api_instance = LumoAuthApiClient::AdminAgentStopsApi.new
org_id = 'org_id_example' # String | 
opts = {
  agent_id: 'agent_id_example', # String | Only the stops of this agent.
  limit: 56 # Integer | 
}

begin
  # List the stops of agents
  result = api_instance.admin_agent_stops_list(org_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminAgentStopsApi->admin_agent_stops_list: #{e}"
end
```

#### Using the admin_agent_stops_list_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminAgentStopsListResponse>, Integer, Hash)> admin_agent_stops_list_with_http_info(org_id, opts)

```ruby
begin
  # List the stops of agents
  data, status_code, headers = api_instance.admin_agent_stops_list_with_http_info(org_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminAgentStopsListResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminAgentStopsApi->admin_agent_stops_list_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **agent_id** | **String** | Only the stops of this agent. | [optional] |
| **limit** | **Integer** |  | [optional][default to 20] |

### Return type

[**AdminAgentStopsListResponse**](AdminAgentStopsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_agent_stops_report

> <AdminAgentStopsReportResponse> admin_agent_stops_report(org_id, stop_id)

Get the containment report of one stop

What the stop ended, where it holds already, until when a token that was alive can still be accepted by a resource server that verifies it by itself, what LumoAuth admitted for the agent after the stop (this list should be empty) and what was reported after the stop.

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

api_instance = LumoAuthApiClient::AdminAgentStopsApi.new
org_id = 'org_id_example' # String | 
stop_id = 'stop_id_example' # String | 

begin
  # Get the containment report of one stop
  result = api_instance.admin_agent_stops_report(org_id, stop_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminAgentStopsApi->admin_agent_stops_report: #{e}"
end
```

#### Using the admin_agent_stops_report_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminAgentStopsReportResponse>, Integer, Hash)> admin_agent_stops_report_with_http_info(org_id, stop_id)

```ruby
begin
  # Get the containment report of one stop
  data, status_code, headers = api_instance.admin_agent_stops_report_with_http_info(org_id, stop_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminAgentStopsReportResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminAgentStopsApi->admin_agent_stops_report_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **stop_id** | **String** |  |  |

### Return type

[**AdminAgentStopsReportResponse**](AdminAgentStopsReportResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_agent_stops_rules

> <AdminAgentStopsRulesResponse> admin_agent_stops_rules(org_id)

List the automatic stop rules

Every rule with its threshold, its response (alert or suspend), the fixed window, the default and the range that the threshold may take.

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

api_instance = LumoAuthApiClient::AdminAgentStopsApi.new
org_id = 'org_id_example' # String | 

begin
  # List the automatic stop rules
  result = api_instance.admin_agent_stops_rules(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminAgentStopsApi->admin_agent_stops_rules: #{e}"
end
```

#### Using the admin_agent_stops_rules_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminAgentStopsRulesResponse>, Integer, Hash)> admin_agent_stops_rules_with_http_info(org_id)

```ruby
begin
  # List the automatic stop rules
  data, status_code, headers = api_instance.admin_agent_stops_rules_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminAgentStopsRulesResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminAgentStopsApi->admin_agent_stops_rules_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

[**AdminAgentStopsRulesResponse**](AdminAgentStopsRulesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_agent_stops_rules_update

> <AdminAgentStopsRulesResponse> admin_agent_stops_rules_update(org_id, admin_agent_stops_rules_update_request)

Change automatic stop rules

Send only the rules to change. A rule that is not named keeps its setting. A threshold outside the rule's range is refused, and so is an unknown rule or field value. The change is written to the audit log.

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

api_instance = LumoAuthApiClient::AdminAgentStopsApi.new
org_id = 'org_id_example' # String | 
admin_agent_stops_rules_update_request = LumoAuthApiClient::AdminAgentStopsRulesUpdateRequest.new # AdminAgentStopsRulesUpdateRequest | 

begin
  # Change automatic stop rules
  result = api_instance.admin_agent_stops_rules_update(org_id, admin_agent_stops_rules_update_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminAgentStopsApi->admin_agent_stops_rules_update: #{e}"
end
```

#### Using the admin_agent_stops_rules_update_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminAgentStopsRulesResponse>, Integer, Hash)> admin_agent_stops_rules_update_with_http_info(org_id, admin_agent_stops_rules_update_request)

```ruby
begin
  # Change automatic stop rules
  data, status_code, headers = api_instance.admin_agent_stops_rules_update_with_http_info(org_id, admin_agent_stops_rules_update_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminAgentStopsRulesResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminAgentStopsApi->admin_agent_stops_rules_update_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **admin_agent_stops_rules_update_request** | [**AdminAgentStopsRulesUpdateRequest**](AdminAgentStopsRulesUpdateRequest.md) |  |  |

### Return type

[**AdminAgentStopsRulesResponse**](AdminAgentStopsRulesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

