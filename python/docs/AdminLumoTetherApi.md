# lumoauth_api_client.AdminLumoTetherApi

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**admin_tether_devices_approve**](AdminLumoTetherApi.md#admin_tether_devices_approve) | **POST** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/approve | Approve a Lumo Tether device
[**admin_tether_devices_get**](AdminLumoTetherApi.md#admin_tether_devices_get) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId} | Get a Lumo Tether device
[**admin_tether_devices_inventory**](AdminLumoTetherApi.md#admin_tether_devices_inventory) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/inventory | List the inventory files of a Lumo Tether device
[**admin_tether_devices_inventory_changes**](AdminLumoTetherApi.md#admin_tether_devices_inventory_changes) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/inventory/changes | List the inventory changes of a Lumo Tether device
[**admin_tether_devices_list**](AdminLumoTetherApi.md#admin_tether_devices_list) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices | List Lumo Tether devices
[**admin_tether_devices_revoke**](AdminLumoTetherApi.md#admin_tether_devices_revoke) | **POST** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/revoke | Revoke a Lumo Tether device
[**admin_tether_events_list**](AdminLumoTetherApi.md#admin_tether_events_list) | **GET** /orgs/{orgId}/api/v1/admin/tether/events | List coding agent events
[**admin_tether_events_list_content**](AdminLumoTetherApi.md#admin_tether_events_list_content) | **GET** /orgs/{orgId}/api/v1/admin/tether/events-with-content | List coding agent events with their content
[**admin_tether_policy_get**](AdminLumoTetherApi.md#admin_tether_policy_get) | **GET** /orgs/{orgId}/api/v1/admin/tether/policy | Get the Lumo Tether collection policy
[**admin_tether_policy_update**](AdminLumoTetherApi.md#admin_tether_policy_update) | **PUT** /orgs/{orgId}/api/v1/admin/tether/policy | Update the Lumo Tether collection policy
[**admin_tether_rules_get**](AdminLumoTetherApi.md#admin_tether_rules_get) | **GET** /orgs/{orgId}/api/v1/admin/tether/rules | Get the Lumo Tether rules
[**admin_tether_rules_replace**](AdminLumoTetherApi.md#admin_tether_rules_replace) | **PUT** /orgs/{orgId}/api/v1/admin/tether/rules | Replace the Lumo Tether rules
[**admin_tether_sessions_events**](AdminLumoTetherApi.md#admin_tether_sessions_events) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id}/events | List the events of a session
[**admin_tether_sessions_events_content**](AdminLumoTetherApi.md#admin_tether_sessions_events_content) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id}/events-with-content | List the events of a session with their content
[**admin_tether_sessions_get**](AdminLumoTetherApi.md#admin_tether_sessions_get) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id} | Get a coding agent session
[**admin_tether_sessions_list**](AdminLumoTetherApi.md#admin_tether_sessions_list) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions | List coding agent sessions
[**admin_tether_settings_get**](AdminLumoTetherApi.md#admin_tether_settings_get) | **GET** /orgs/{orgId}/api/v1/admin/tether/settings | Get the Lumo Tether settings
[**admin_tether_settings_update**](AdminLumoTetherApi.md#admin_tether_settings_update) | **PATCH** /orgs/{orgId}/api/v1/admin/tether/settings | Update the Lumo Tether settings
[**admin_tether_tokens_create**](AdminLumoTetherApi.md#admin_tether_tokens_create) | **POST** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens | Create a Lumo Tether enrollment token
[**admin_tether_tokens_delete**](AdminLumoTetherApi.md#admin_tether_tokens_delete) | **DELETE** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens/{id} | Delete a Lumo Tether enrollment token
[**admin_tether_tokens_list**](AdminLumoTetherApi.md#admin_tether_tokens_list) | **GET** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens | List Lumo Tether enrollment tokens
[**admin_tether_tokens_revoke**](AdminLumoTetherApi.md#admin_tether_tokens_revoke) | **POST** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens/{id}/revoke | Revoke a Lumo Tether enrollment token


# **admin_tether_devices_approve**
> AdminPoppyUpdateResponse admin_tether_devices_approve(org_id, device_id)

Approve a Lumo Tether device

Accepts a device that waits for approval. It sends its records at its next sync.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_poppy_update_response import AdminPoppyUpdateResponse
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    device_id = 'device_id_example' # str | 

    try:
        # Approve a Lumo Tether device
        api_response = api_instance.admin_tether_devices_approve(org_id, device_id)
        print("The response of AdminLumoTetherApi->admin_tether_devices_approve:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_devices_approve: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **device_id** | **str**|  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The device |  -  |
**404** | No such device |  -  |
**409** | conflict: the device does not wait for approval, or the organization&#39;s device allowance is used up (the message says how many devices it may have and how to get more) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_devices_get**
> AdminPoppyUpdateResponse admin_tether_devices_get(org_id, device_id)

Get a Lumo Tether device

One computer: its state, the people on it, and the coding tools that are used there.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_poppy_update_response import AdminPoppyUpdateResponse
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    device_id = 'device_id_example' # str | 

    try:
        # Get a Lumo Tether device
        api_response = api_instance.admin_tether_devices_get(org_id, device_id)
        print("The response of AdminLumoTetherApi->admin_tether_devices_get:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_devices_get: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **device_id** | **str**|  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The device |  -  |
**404** | No such device |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_devices_inventory**
> AdminTetherDevicesListResponse admin_tether_devices_inventory(org_id, device_id, page=page, limit=limit)

List the inventory files of a Lumo Tether device

The instruction, rules, settings, hook, permission and MCP files that the device reported, system-level files first, then by OS account and path. The inventory holds paths, hashes and facts. It never holds the content of a file or the value of a secret: `secret_vars` are the names of the variables, headers or options that hold one. A path is `sha256:<hex>` when the collection policy hashes paths. Files that the device has not reported within the organization's retention period are not returned.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_tether_devices_list_response import AdminTetherDevicesListResponse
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    device_id = 'device_id_example' # str | 
    page = 1 # int |  (optional) (default to 1)
    limit = 25 # int |  (optional) (default to 25)

    try:
        # List the inventory files of a Lumo Tether device
        api_response = api_instance.admin_tether_devices_inventory(org_id, device_id, page=page, limit=limit)
        print("The response of AdminLumoTetherApi->admin_tether_devices_inventory:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_devices_inventory: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **device_id** | **str**|  | 
 **page** | **int**|  | [optional] [default to 1]
 **limit** | **int**|  | [optional] [default to 25]

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | A page of files |  -  |
**404** | No such device |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_devices_inventory_changes**
> AdminTetherDevicesListResponse admin_tether_devices_inventory_changes(org_id, device_id, page=page, limit=limit)

List the inventory changes of a Lumo Tether device

What differed between two reports of the device, newest first: a new file, a changed file, a removed file, each with its findings (a new hook, a switch to acting without asking, a changed API address, a new or changed MCP server). The first report of a device and OS account is the starting point and lists no change. `alerting` says that a finding of the change raises an alert. Changes older than the organization's retention period are not returned.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_tether_devices_list_response import AdminTetherDevicesListResponse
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    device_id = 'device_id_example' # str | 
    page = 1 # int |  (optional) (default to 1)
    limit = 25 # int |  (optional) (default to 25)

    try:
        # List the inventory changes of a Lumo Tether device
        api_response = api_instance.admin_tether_devices_inventory_changes(org_id, device_id, page=page, limit=limit)
        print("The response of AdminLumoTetherApi->admin_tether_devices_inventory_changes:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_devices_inventory_changes: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **device_id** | **str**|  | 
 **page** | **int**|  | [optional] [default to 1]
 **limit** | **int**|  | [optional] [default to 25]

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | A page of changes |  -  |
**404** | No such device |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_devices_list**
> AdminTetherDevicesListResponse admin_tether_devices_list(org_id, status=status, search=search, page=page, limit=limit)

List Lumo Tether devices

The computers that are enrolled in Lumo Tether, newest enrollment first.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_tether_devices_list_response import AdminTetherDevicesListResponse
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    status = all # str |  (optional) (default to all)
    search = 'search_example' # str | Part of a host name, device ID, serial number, or of the name, email address or OS account of a person on the device. (optional)
    page = 1 # int |  (optional) (default to 1)
    limit = 25 # int |  (optional) (default to 25)

    try:
        # List Lumo Tether devices
        api_response = api_instance.admin_tether_devices_list(org_id, status=status, search=search, page=page, limit=limit)
        print("The response of AdminLumoTetherApi->admin_tether_devices_list:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_devices_list: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **status** | **str**|  | [optional] [default to all]
 **search** | **str**| Part of a host name, device ID, serial number, or of the name, email address or OS account of a person on the device. | [optional] 
 **page** | **int**|  | [optional] [default to 1]
 **limit** | **int**|  | [optional] [default to 25]

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | A page of devices |  -  |
**422** | validation_error: unknown status |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_devices_revoke**
> AdminPoppyUpdateResponse admin_tether_devices_revoke(org_id, device_id)

Revoke a Lumo Tether device

Refuses every later request of the device. Another device can then enroll in its place. Its records stay. A device that is already revoked stays as it is.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_poppy_update_response import AdminPoppyUpdateResponse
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    device_id = 'device_id_example' # str | 

    try:
        # Revoke a Lumo Tether device
        api_response = api_instance.admin_tether_devices_revoke(org_id, device_id)
        print("The response of AdminLumoTetherApi->admin_tether_devices_revoke:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_devices_revoke: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **device_id** | **str**|  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The device |  -  |
**404** | No such device |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_events_list**
> AdminTetherSessionsEventsResponse admin_tether_events_list(org_id, person=person, computer=computer, repo=repo, tool=tool, kind=kind, category=category, risk=risk, outcome=outcome, var_from=var_from, to=to, cursor=cursor, limit=limit)

List coding agent events

Prompts, commands, file changes and tool calls of every device, newest first, without content. Without `from`, the last 30 days. Times are UTC. Records older than the organization's retention period are never returned.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_tether_sessions_events_response import AdminTetherSessionsEventsResponse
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    person = 'person_example' # str |  (optional)
    computer = 'computer_example' # str |  (optional)
    repo = 'repo_example' # str |  (optional)
    tool = 'tool_example' # str |  (optional)
    kind = 'kind_example' # str |  (optional)
    category = 'category_example' # str |  (optional)
    risk = 'risk_example' # str |  (optional)
    outcome = 'outcome_example' # str | `blocked`: a rule stopped the action. `would_block` and `would_ask`: a rule matched and only recorded the action. `asked`: a rule put the action to a person or to the developer (the event carries `approval`). (optional)
    var_from = '2013-10-20' # date |  (optional)
    to = '2013-10-20' # date |  (optional)
    cursor = 'cursor_example' # str | `next_cursor` of the previous answer. (optional)
    limit = 25 # int |  (optional) (default to 25)

    try:
        # List coding agent events
        api_response = api_instance.admin_tether_events_list(org_id, person=person, computer=computer, repo=repo, tool=tool, kind=kind, category=category, risk=risk, outcome=outcome, var_from=var_from, to=to, cursor=cursor, limit=limit)
        print("The response of AdminLumoTetherApi->admin_tether_events_list:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_events_list: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **person** | **str**|  | [optional] 
 **computer** | **str**|  | [optional] 
 **repo** | **str**|  | [optional] 
 **tool** | **str**|  | [optional] 
 **kind** | **str**|  | [optional] 
 **category** | **str**|  | [optional] 
 **risk** | **str**|  | [optional] 
 **outcome** | **str**| &#x60;blocked&#x60;: a rule stopped the action. &#x60;would_block&#x60; and &#x60;would_ask&#x60;: a rule matched and only recorded the action. &#x60;asked&#x60;: a rule put the action to a person or to the developer (the event carries &#x60;approval&#x60;). | [optional] 
 **var_from** | **date**|  | [optional] 
 **to** | **date**|  | [optional] 
 **cursor** | **str**| &#x60;next_cursor&#x60; of the previous answer. | [optional] 
 **limit** | **int**|  | [optional] [default to 25]

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Events |  -  |
**422** | validation_error: an unknown filter value, an unreadable date or cursor |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_events_list_content**
> AdminTetherSessionsEventsResponse admin_tether_events_list_content(org_id, person=person, computer=computer, repo=repo, tool=tool, kind=kind, category=category, risk=risk, outcome=outcome, var_from=var_from, to=to, cursor=cursor, limit=limit)

List coding agent events with their content

Like the list of events, with the recorded prompts, commands, inputs and outputs, and with the same filters. Needs the permission `tether.view-content` and the scope `admin:tether-content:read`. Each request is written to the audit log.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_tether_sessions_events_response import AdminTetherSessionsEventsResponse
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    person = 'person_example' # str |  (optional)
    computer = 'computer_example' # str |  (optional)
    repo = 'repo_example' # str |  (optional)
    tool = 'tool_example' # str |  (optional)
    kind = 'kind_example' # str |  (optional)
    category = 'category_example' # str |  (optional)
    risk = 'risk_example' # str |  (optional)
    outcome = 'outcome_example' # str | As on the list of events. (optional)
    var_from = '2013-10-20' # date |  (optional)
    to = '2013-10-20' # date |  (optional)
    cursor = 'cursor_example' # str |  (optional)
    limit = 25 # int |  (optional) (default to 25)

    try:
        # List coding agent events with their content
        api_response = api_instance.admin_tether_events_list_content(org_id, person=person, computer=computer, repo=repo, tool=tool, kind=kind, category=category, risk=risk, outcome=outcome, var_from=var_from, to=to, cursor=cursor, limit=limit)
        print("The response of AdminLumoTetherApi->admin_tether_events_list_content:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_events_list_content: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **person** | **str**|  | [optional] 
 **computer** | **str**|  | [optional] 
 **repo** | **str**|  | [optional] 
 **tool** | **str**|  | [optional] 
 **kind** | **str**|  | [optional] 
 **category** | **str**|  | [optional] 
 **risk** | **str**|  | [optional] 
 **outcome** | **str**| As on the list of events. | [optional] 
 **var_from** | **date**|  | [optional] 
 **to** | **date**|  | [optional] 
 **cursor** | **str**|  | [optional] 
 **limit** | **int**|  | [optional] [default to 25]

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Events |  -  |
**422** | validation_error |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_policy_get**
> AdminPoppyUpdateResponse admin_tether_policy_get(org_id)

Get the Lumo Tether collection policy

What Lumo Tether records on developers' computers. The rules have their own endpoint; both share one version number.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_poppy_update_response import AdminPoppyUpdateResponse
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 

    try:
        # Get the Lumo Tether collection policy
        api_response = api_instance.admin_tether_policy_get(org_id)
        print("The response of AdminLumoTetherApi->admin_tether_policy_get:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_policy_get: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The policy |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_policy_update**
> AdminPoppyUpdateResponse admin_tether_policy_update(org_id, admin_tether_policy_update_request)

Update the Lumo Tether collection policy

Send the settings that change; a setting that is not sent keeps its value. Devices apply the new version at their next sync. Tell your developers before you record what they type: in some countries the law or a works council requires it.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_poppy_update_response import AdminPoppyUpdateResponse
from lumoauth_api_client.models.admin_tether_policy_update_request import AdminTetherPolicyUpdateRequest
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    admin_tether_policy_update_request = lumoauth_api_client.AdminTetherPolicyUpdateRequest() # AdminTetherPolicyUpdateRequest | 

    try:
        # Update the Lumo Tether collection policy
        api_response = api_instance.admin_tether_policy_update(org_id, admin_tether_policy_update_request)
        print("The response of AdminLumoTetherApi->admin_tether_policy_update:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_policy_update: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **admin_tether_policy_update_request** | [**AdminTetherPolicyUpdateRequest**](AdminTetherPolicyUpdateRequest.md)|  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The stored policy |  -  |
**409** | conflict: the stored version is another one; &#x60;details.version&#x60; names it |  -  |
**422** | validation_error: the message names the setting |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_rules_get**
> AdminPoppyUpdateResponse admin_tether_rules_get(org_id)

Get the Lumo Tether rules

The rules that devices apply before a coding agent runs a tool, in order: the first enabled rule that matches decides.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_poppy_update_response import AdminPoppyUpdateResponse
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 

    try:
        # Get the Lumo Tether rules
        api_response = api_instance.admin_tether_rules_get(org_id)
        print("The response of AdminLumoTetherApi->admin_tether_rules_get:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_rules_get: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The rules |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_rules_replace**
> AdminPoppyUpdateResponse admin_tether_rules_replace(org_id, admin_tether_rules_replace_request)

Replace the Lumo Tether rules

Replaces the whole list of rules. A rule that is not in `list` is deleted. Keep the `id` of a rule to keep its history; a rule without one gets a new ID. A rule that keeps its `id` and its `effect` also keeps `severity`, `mode`, `monitor_until` and `approver` when they are not sent. The settings of the rule set (`fail`, `message`, `mode`, `monitor_until`, `ask_seconds`) keep their stored value when they are not sent. Devices apply the new version at their next sync. Whether a Deny rule blocks an action also depends on the plan and the device seats: see `mode` in the settings.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_poppy_update_response import AdminPoppyUpdateResponse
from lumoauth_api_client.models.admin_tether_rules_replace_request import AdminTetherRulesReplaceRequest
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    admin_tether_rules_replace_request = lumoauth_api_client.AdminTetherRulesReplaceRequest() # AdminTetherRulesReplaceRequest | 

    try:
        # Replace the Lumo Tether rules
        api_response = api_instance.admin_tether_rules_replace(org_id, admin_tether_rules_replace_request)
        print("The response of AdminLumoTetherApi->admin_tether_rules_replace:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_rules_replace: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **admin_tether_rules_replace_request** | [**AdminTetherRulesReplaceRequest**](AdminTetherRulesReplaceRequest.md)|  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The stored rules |  -  |
**409** | conflict: the stored version is another one; &#x60;details.version&#x60; names it |  -  |
**422** | validation_error: the message names the rule and the setting |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_sessions_events**
> AdminTetherSessionsEventsResponse admin_tether_sessions_events(org_id, id, cursor=cursor)

List the events of a session

What happened in a session, oldest first, 100 events at a time, without content. `has_content` says that content was recorded.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_tether_sessions_events_response import AdminTetherSessionsEventsResponse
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    id = 'id_example' # str | 
    cursor = 'cursor_example' # str | `next_cursor` of the previous answer. (optional)

    try:
        # List the events of a session
        api_response = api_instance.admin_tether_sessions_events(org_id, id, cursor=cursor)
        print("The response of AdminLumoTetherApi->admin_tether_sessions_events:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_sessions_events: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **id** | **str**|  | 
 **cursor** | **str**| &#x60;next_cursor&#x60; of the previous answer. | [optional] 

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Events |  -  |
**404** | No such session |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_sessions_events_content**
> AdminTetherSessionsEventsResponse admin_tether_sessions_events_content(org_id, id, cursor=cursor)

List the events of a session with their content

Like the events of a session, with the recorded prompts, commands, inputs and outputs. Needs the permission `tether.view-content` and the scope `admin:tether-content:read`. Each request is written to the audit log.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_tether_sessions_events_response import AdminTetherSessionsEventsResponse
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    id = 'id_example' # str | 
    cursor = 'cursor_example' # str | `next_cursor` of the previous answer. (optional)

    try:
        # List the events of a session with their content
        api_response = api_instance.admin_tether_sessions_events_content(org_id, id, cursor=cursor)
        print("The response of AdminLumoTetherApi->admin_tether_sessions_events_content:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_sessions_events_content: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **id** | **str**|  | 
 **cursor** | **str**| &#x60;next_cursor&#x60; of the previous answer. | [optional] 

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Events |  -  |
**404** | No such session |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_sessions_get**
> AdminPoppyUpdateResponse admin_tether_sessions_get(org_id, id)

Get a coding agent session

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_poppy_update_response import AdminPoppyUpdateResponse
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    id = 'id_example' # str | 

    try:
        # Get a coding agent session
        api_response = api_instance.admin_tether_sessions_get(org_id, id)
        print("The response of AdminLumoTetherApi->admin_tether_sessions_get:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_sessions_get: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **id** | **str**|  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The session |  -  |
**404** | No such session, or it is older than the retention period |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_sessions_list**
> AdminTetherDevicesListResponse admin_tether_sessions_list(org_id, person=person, computer=computer, repo=repo, tool=tool, var_from=var_from, to=to, page=page, limit=limit)

List coding agent sessions

The sessions of coding agents, latest activity first. Times are UTC. Records older than the organization's retention period are never returned.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_tether_devices_list_response import AdminTetherDevicesListResponse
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    person = 'person_example' # str | Part of a name, an email address or an OS account. (optional)
    computer = 'computer_example' # str | Part of a host name, or a device ID. (optional)
    repo = 'github.com/acme/app' # str |  (optional)
    tool = 'tool_example' # str |  (optional)
    var_from = '2013-10-20' # date | First day. (optional)
    to = '2013-10-20' # date | Last day, included. (optional)
    page = 1 # int |  (optional) (default to 1)
    limit = 25 # int |  (optional) (default to 25)

    try:
        # List coding agent sessions
        api_response = api_instance.admin_tether_sessions_list(org_id, person=person, computer=computer, repo=repo, tool=tool, var_from=var_from, to=to, page=page, limit=limit)
        print("The response of AdminLumoTetherApi->admin_tether_sessions_list:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_sessions_list: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **person** | **str**| Part of a name, an email address or an OS account. | [optional] 
 **computer** | **str**| Part of a host name, or a device ID. | [optional] 
 **repo** | **str**|  | [optional] 
 **tool** | **str**|  | [optional] 
 **var_from** | **date**| First day. | [optional] 
 **to** | **date**| Last day, included. | [optional] 
 **page** | **int**|  | [optional] [default to 1]
 **limit** | **int**|  | [optional] [default to 25]

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | A page of sessions |  -  |
**422** | validation_error: an unknown filter value or an unreadable date |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_settings_get**
> AdminTetherSettingsGetResponse admin_tether_settings_get(org_id)

Get the Lumo Tether settings

Whether a new device waits for approval, how long records are kept, whether rules deny or only record now, and how many devices may enroll. The mode and the device numbers follow the plan and the device seats; they are read-only here.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_tether_settings_get_response import AdminTetherSettingsGetResponse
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 

    try:
        # Get the Lumo Tether settings
        api_response = api_instance.admin_tether_settings_get(org_id)
        print("The response of AdminLumoTetherApi->admin_tether_settings_get:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_settings_get: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 

### Return type

[**AdminTetherSettingsGetResponse**](AdminTetherSettingsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The settings |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_settings_update**
> AdminPoppyUpdateResponse admin_tether_settings_update(org_id, admin_tether_settings_update_request)

Update the Lumo Tether settings

A setting that is not sent keeps its value. A shorter retention period deletes older records the next night; they cannot be restored. Switching approval off does not approve the devices that already wait.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_poppy_update_response import AdminPoppyUpdateResponse
from lumoauth_api_client.models.admin_tether_settings_update_request import AdminTetherSettingsUpdateRequest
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    admin_tether_settings_update_request = lumoauth_api_client.AdminTetherSettingsUpdateRequest() # AdminTetherSettingsUpdateRequest | 

    try:
        # Update the Lumo Tether settings
        api_response = api_instance.admin_tether_settings_update(org_id, admin_tether_settings_update_request)
        print("The response of AdminLumoTetherApi->admin_tether_settings_update:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_settings_update: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **admin_tether_settings_update_request** | [**AdminTetherSettingsUpdateRequest**](AdminTetherSettingsUpdateRequest.md)|  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The stored settings |  -  |
**422** | validation_error |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_tokens_create**
> AdminPoppyUpdateResponse admin_tether_tokens_create(org_id, admin_tether_tokens_create_request)

Create a Lumo Tether enrollment token

A computer enrolls with the token without anyone signing in. The answer holds the token; it cannot be read again.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_poppy_update_response import AdminPoppyUpdateResponse
from lumoauth_api_client.models.admin_tether_tokens_create_request import AdminTetherTokensCreateRequest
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    admin_tether_tokens_create_request = lumoauth_api_client.AdminTetherTokensCreateRequest() # AdminTetherTokensCreateRequest | 

    try:
        # Create a Lumo Tether enrollment token
        api_response = api_instance.admin_tether_tokens_create(org_id, admin_tether_tokens_create_request)
        print("The response of AdminLumoTetherApi->admin_tether_tokens_create:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_tokens_create: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **admin_tether_tokens_create_request** | [**AdminTetherTokensCreateRequest**](AdminTetherTokensCreateRequest.md)|  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**201** | The token. &#x60;token&#x60; is returned only here. |  -  |
**422** | validation_error |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_tokens_delete**
> MessageResponse admin_tether_tokens_delete(org_id, id)

Delete a Lumo Tether enrollment token

Removes a token that was revoked or has expired from the list. A token that can still enroll computers is refused: revoke it first. Computers that the token enrolled stay enrolled.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.message_response import MessageResponse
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    id = 'id_example' # str | 

    try:
        # Delete a Lumo Tether enrollment token
        api_response = api_instance.admin_tether_tokens_delete(org_id, id)
        print("The response of AdminLumoTetherApi->admin_tether_tokens_delete:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_tokens_delete: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **id** | **str**|  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The token is deleted |  -  |
**404** | No such token |  -  |
**409** | conflict: the token is neither revoked nor expired |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_tokens_list**
> AdminTetherDevicesListResponse admin_tether_tokens_list(org_id, page=page, limit=limit)

List Lumo Tether enrollment tokens

The enrollment tokens, newest first. The token itself is never returned here, only its first characters.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_tether_devices_list_response import AdminTetherDevicesListResponse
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    page = 1 # int |  (optional) (default to 1)
    limit = 25 # int |  (optional) (default to 25)

    try:
        # List Lumo Tether enrollment tokens
        api_response = api_instance.admin_tether_tokens_list(org_id, page=page, limit=limit)
        print("The response of AdminLumoTetherApi->admin_tether_tokens_list:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_tokens_list: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **page** | **int**|  | [optional] [default to 1]
 **limit** | **int**|  | [optional] [default to 25]

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | A page of tokens |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_tether_tokens_revoke**
> AdminPoppyUpdateResponse admin_tether_tokens_revoke(org_id, id)

Revoke a Lumo Tether enrollment token

No more computers can enroll with the token. Computers that it enrolled stay enrolled.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_poppy_update_response import AdminPoppyUpdateResponse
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
    api_instance = lumoauth_api_client.AdminLumoTetherApi(api_client)
    org_id = 'org_id_example' # str | 
    id = 'id_example' # str | 

    try:
        # Revoke a Lumo Tether enrollment token
        api_response = api_instance.admin_tether_tokens_revoke(org_id, id)
        print("The response of AdminLumoTetherApi->admin_tether_tokens_revoke:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminLumoTetherApi->admin_tether_tokens_revoke: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **id** | **str**|  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The token, without its value |  -  |
**404** | No such token |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

