# lumoauth_api_client.AdminMcpApi

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**admin_mcp_local_servers_ready**](AdminMcpApi.md#admin_mcp_local_servers_ready) | **POST** /orgs/{orgId}/api/v1/admin/mcp/local-servers | Register an MCP server on localhost, or get a new key for it
[**admin_mcp_servers_create**](AdminMcpApi.md#admin_mcp_servers_create) | **POST** /orgs/{orgId}/api/v1/admin/mcp/servers | Register an MCP server
[**admin_mcp_servers_delete**](AdminMcpApi.md#admin_mcp_servers_delete) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Delete an MCP server
[**admin_mcp_servers_get**](AdminMcpApi.md#admin_mcp_servers_get) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Get an MCP server
[**admin_mcp_servers_grants_list**](AdminMcpApi.md#admin_mcp_servers_grants_list) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants | List the agents allowed to call tools of an MCP server
[**admin_mcp_servers_grants_remove**](AdminMcpApi.md#admin_mcp_servers_grants_remove) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/{agentId} | Remove every grant of an agent on an MCP server
[**admin_mcp_servers_grants_set**](AdminMcpApi.md#admin_mcp_servers_grants_set) | **PUT** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/{agentId} | Set the tools of an MCP server that an agent may call
[**admin_mcp_servers_list**](AdminMcpApi.md#admin_mcp_servers_list) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers | List MCP servers
[**admin_mcp_servers_server_key_create**](AdminMcpApi.md#admin_mcp_servers_server_key_create) | **POST** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/server-key | Create or replace the server key of an MCP server
[**admin_mcp_servers_server_key_revoke**](AdminMcpApi.md#admin_mcp_servers_server_key_revoke) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/server-key | Remove every server key of an MCP server
[**admin_mcp_servers_tools_approve**](AdminMcpApi.md#admin_mcp_servers_tools_approve) | **POST** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/tools/approve | Approve tool definitions of an MCP server
[**admin_mcp_servers_tools_kind**](AdminMcpApi.md#admin_mcp_servers_tools_kind) | **POST** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/tools/kind | Set the kind of a tool of an MCP server
[**admin_mcp_servers_tools_list**](AdminMcpApi.md#admin_mcp_servers_tools_list) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/tools | List the tools of an MCP server (tool inventory)
[**admin_mcp_servers_user_grants_list**](AdminMcpApi.md#admin_mcp_servers_user_grants_list) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/users | List the people allowed to call tools of an MCP server
[**admin_mcp_servers_user_grants_remove**](AdminMcpApi.md#admin_mcp_servers_user_grants_remove) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/users/{userId} | Remove every grant of a user on an MCP server
[**admin_mcp_servers_user_grants_set**](AdminMcpApi.md#admin_mcp_servers_user_grants_set) | **PUT** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/users/{userId} | Set the tools of an MCP server that a user may call
[**patch_admin_mcp_servers_update**](AdminMcpApi.md#patch_admin_mcp_servers_update) | **PATCH** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Update an MCP server
[**put_admin_mcp_servers_update**](AdminMcpApi.md#put_admin_mcp_servers_update) | **PUT** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Update an MCP server (same as PATCH: only the fields that are sent change)


# **admin_mcp_local_servers_ready**
> AdminMcpLocalServersReadyResponse admin_mcp_local_servers_ready(org_id, admin_mcp_local_servers_ready_request)

Register an MCP server on localhost, or get a new key for it

Registers an MCP server whose Resource URI is a loopback address in local development mode, and returns its server key once. When the address is registered already and the server is in local development mode, the call changes no setting and returns a new key; the earlier key stays valid for 24 hours. `npx lumoauth dev` uses this call. A public address is registered with POST /admin/mcp/servers.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_mcp_local_servers_ready_request import AdminMcpLocalServersReadyRequest
from lumoauth_api_client.models.admin_mcp_local_servers_ready_response import AdminMcpLocalServersReadyResponse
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
    api_instance = lumoauth_api_client.AdminMcpApi(api_client)
    org_id = 'org_id_example' # str | 
    admin_mcp_local_servers_ready_request = lumoauth_api_client.AdminMcpLocalServersReadyRequest() # AdminMcpLocalServersReadyRequest | 

    try:
        # Register an MCP server on localhost, or get a new key for it
        api_response = api_instance.admin_mcp_local_servers_ready(org_id, admin_mcp_local_servers_ready_request)
        print("The response of AdminMcpApi->admin_mcp_local_servers_ready:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminMcpApi->admin_mcp_local_servers_ready: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **admin_mcp_local_servers_ready_request** | [**AdminMcpLocalServersReadyRequest**](AdminMcpLocalServersReadyRequest.md)|  | 

### Return type

[**AdminMcpLocalServersReadyResponse**](AdminMcpLocalServersReadyResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The server existed; new key |  -  |
**201** | Server registered |  -  |
**400** | resource_uri is not a loopback address, or an unknown preset |  -  |
**409** | The address belongs to a server that is not in local development mode |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_mcp_servers_create**
> AdminMcpServersCreateResponse admin_mcp_servers_create(org_id, mcp_server_write)

Register an MCP server

The `resource_uri` is stored and returned in canonical form: lower-case scheme and host, no default port, no trailing slash, no dot segments. Token requests match it in any equivalent spelling.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_mcp_servers_create_response import AdminMcpServersCreateResponse
from lumoauth_api_client.models.mcp_server_write import McpServerWrite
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
    api_instance = lumoauth_api_client.AdminMcpApi(api_client)
    org_id = 'org_id_example' # str | 
    mcp_server_write = lumoauth_api_client.McpServerWrite() # McpServerWrite | 

    try:
        # Register an MCP server
        api_response = api_instance.admin_mcp_servers_create(org_id, mcp_server_write)
        print("The response of AdminMcpApi->admin_mcp_servers_create:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminMcpApi->admin_mcp_servers_create: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **mcp_server_write** | [**McpServerWrite**](McpServerWrite.md)|  | 

### Return type

[**AdminMcpServersCreateResponse**](AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**201** | MCP server created |  -  |
**400** | Invalid resource_uri, or a field that cannot be set (include_scope_in_challenge, bearer_methods_supported) |  -  |
**409** | An MCP server with this resource_uri already exists |  -  |
**422** | validation_error |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_mcp_servers_delete**
> MessageResponse admin_mcp_servers_delete(org_id, server_id)

Delete an MCP server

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
    api_instance = lumoauth_api_client.AdminMcpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 

    try:
        # Delete an MCP server
        api_response = api_instance.admin_mcp_servers_delete(org_id, server_id)
        print("The response of AdminMcpApi->admin_mcp_servers_delete:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminMcpApi->admin_mcp_servers_delete: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 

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
**200** | MCP server deleted |  -  |
**404** | MCP server not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_mcp_servers_get**
> AdminMcpServersGetResponse admin_mcp_servers_get(org_id, server_id)

Get an MCP server

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_mcp_servers_get_response import AdminMcpServersGetResponse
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
    api_instance = lumoauth_api_client.AdminMcpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 

    try:
        # Get an MCP server
        api_response = api_instance.admin_mcp_servers_get(org_id, server_id)
        print("The response of AdminMcpApi->admin_mcp_servers_get:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminMcpApi->admin_mcp_servers_get: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 

### Return type

[**AdminMcpServersGetResponse**](AdminMcpServersGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | MCP server |  -  |
**404** | MCP server not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_mcp_servers_grants_list**
> AdminMcpServersGrantsListResponse admin_mcp_servers_grants_list(org_id, server_id, agent_id=agent_id)

List the agents allowed to call tools of an MCP server

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_mcp_servers_grants_list_response import AdminMcpServersGrantsListResponse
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
    api_instance = lumoauth_api_client.AdminMcpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 
    agent_id = 'agent_id_example' # str | Only the grants of this agent (agentId or numeric id). (optional)

    try:
        # List the agents allowed to call tools of an MCP server
        api_response = api_instance.admin_mcp_servers_grants_list(org_id, server_id, agent_id=agent_id)
        print("The response of AdminMcpApi->admin_mcp_servers_grants_list:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminMcpApi->admin_mcp_servers_grants_list: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 
 **agent_id** | **str**| Only the grants of this agent (agentId or numeric id). | [optional] 

### Return type

[**AdminMcpServersGrantsListResponse**](AdminMcpServersGrantsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | One entry per agent that holds a grant on the server. |  -  |
**404** | MCP server or agent not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_mcp_servers_grants_remove**
> AdminMcpServersGrantsRemoveResponse admin_mcp_servers_grants_remove(org_id, server_id, agent_id)

Remove every grant of an agent on an MCP server

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_mcp_servers_grants_remove_response import AdminMcpServersGrantsRemoveResponse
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
    api_instance = lumoauth_api_client.AdminMcpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 
    agent_id = 'agent_id_example' # str | 

    try:
        # Remove every grant of an agent on an MCP server
        api_response = api_instance.admin_mcp_servers_grants_remove(org_id, server_id, agent_id)
        print("The response of AdminMcpApi->admin_mcp_servers_grants_remove:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminMcpApi->admin_mcp_servers_grants_remove: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 
 **agent_id** | **str**|  | 

### Return type

[**AdminMcpServersGrantsRemoveResponse**](AdminMcpServersGrantsRemoveResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The agent may no longer call tools of the server. |  -  |
**404** | MCP server or agent not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_mcp_servers_grants_set**
> AdminMcpServersGrantsSetResponse admin_mcp_servers_grants_set(org_id, server_id, agent_id, admin_mcp_servers_grants_set_request)

Set the tools of an MCP server that an agent may call

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_mcp_servers_grants_set_request import AdminMcpServersGrantsSetRequest
from lumoauth_api_client.models.admin_mcp_servers_grants_set_response import AdminMcpServersGrantsSetResponse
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
    api_instance = lumoauth_api_client.AdminMcpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 
    agent_id = 'agent_id_example' # str | 
    admin_mcp_servers_grants_set_request = lumoauth_api_client.AdminMcpServersGrantsSetRequest() # AdminMcpServersGrantsSetRequest | 

    try:
        # Set the tools of an MCP server that an agent may call
        api_response = api_instance.admin_mcp_servers_grants_set(org_id, server_id, agent_id, admin_mcp_servers_grants_set_request)
        print("The response of AdminMcpApi->admin_mcp_servers_grants_set:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminMcpApi->admin_mcp_servers_grants_set: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 
 **agent_id** | **str**|  | 
 **admin_mcp_servers_grants_set_request** | [**AdminMcpServersGrantsSetRequest**](AdminMcpServersGrantsSetRequest.md)|  | 

### Return type

[**AdminMcpServersGrantsSetResponse**](AdminMcpServersGrantsSetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The agent&#39;s grants on the server after the change. |  -  |
**400** | Neither tools nor all_tools sent, tools is not a list of names, a name contains / : # or *, is empty or too long, or more than 200 names |  -  |
**404** | MCP server or agent not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_mcp_servers_list**
> AdminMcpServersListResponse admin_mcp_servers_list(org_id, page=page, limit=limit, search=search)

List MCP servers

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_mcp_servers_list_response import AdminMcpServersListResponse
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
    api_instance = lumoauth_api_client.AdminMcpApi(api_client)
    org_id = 'org_id_example' # str | 
    page = 1 # int | Page number. (optional) (default to 1)
    limit = 25 # int | MCP servers per page (1 to 100). (optional) (default to 25)
    search = 'search_example' # str | MCP servers whose name, server ID or resource URI contains this text (case-sensitive). (optional)

    try:
        # List MCP servers
        api_response = api_instance.admin_mcp_servers_list(org_id, page=page, limit=limit, search=search)
        print("The response of AdminMcpApi->admin_mcp_servers_list:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminMcpApi->admin_mcp_servers_list: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **page** | **int**| Page number. | [optional] [default to 1]
 **limit** | **int**| MCP servers per page (1 to 100). | [optional] [default to 25]
 **search** | **str**| MCP servers whose name, server ID or resource URI contains this text (case-sensitive). | [optional] 

### Return type

[**AdminMcpServersListResponse**](AdminMcpServersListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | MCP servers |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_mcp_servers_server_key_create**
> AdminMcpServersServerKeyCreateResponse admin_mcp_servers_server_key_create(org_id, server_id, admin_mcp_servers_server_key_create_request=admin_mcp_servers_server_key_create_request)

Create or replace the server key of an MCP server

The server key is the credential with which the MCP server asks LumoAuth as itself: for the stop check before a tool runs, for per-tool decisions and to report its tools. Without a body LumoAuth creates an Ed25519 key pair, returns the private half once (`server_key`, for the environment value LUMOAUTH_MCP_SERVER_KEY) and stores only the public half. With `public_key` it registers a key pair that you created yourself. A key that this call replaces stays valid for 24 hours, so you can deploy the new one without a gap.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_mcp_servers_server_key_create_request import AdminMcpServersServerKeyCreateRequest
from lumoauth_api_client.models.admin_mcp_servers_server_key_create_response import AdminMcpServersServerKeyCreateResponse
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
    api_instance = lumoauth_api_client.AdminMcpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 
    admin_mcp_servers_server_key_create_request = lumoauth_api_client.AdminMcpServersServerKeyCreateRequest() # AdminMcpServersServerKeyCreateRequest |  (optional)

    try:
        # Create or replace the server key of an MCP server
        api_response = api_instance.admin_mcp_servers_server_key_create(org_id, server_id, admin_mcp_servers_server_key_create_request=admin_mcp_servers_server_key_create_request)
        print("The response of AdminMcpApi->admin_mcp_servers_server_key_create:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminMcpApi->admin_mcp_servers_server_key_create: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 
 **admin_mcp_servers_server_key_create_request** | [**AdminMcpServersServerKeyCreateRequest**](AdminMcpServersServerKeyCreateRequest.md)|  | [optional] 

### Return type

[**AdminMcpServersServerKeyCreateResponse**](AdminMcpServersServerKeyCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**201** | The key. &#x60;server_key&#x60; is returned only here. |  -  |
**400** | public_key is not an Ed25519 public key, or the server checks no token |  -  |
**401** | insufficient_user_authentication: the access token needs a recent sign-in |  -  |
**404** | MCP server not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_mcp_servers_server_key_revoke**
> MessageResponse admin_mcp_servers_server_key_revoke(org_id, server_id)

Remove every server key of an MCP server

After this the MCP server can no longer ask LumoAuth as itself. A server that still runs with the removed key then refuses tool calls until a new key is deployed.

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
    api_instance = lumoauth_api_client.AdminMcpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 

    try:
        # Remove every server key of an MCP server
        api_response = api_instance.admin_mcp_servers_server_key_revoke(org_id, server_id)
        print("The response of AdminMcpApi->admin_mcp_servers_server_key_revoke:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminMcpApi->admin_mcp_servers_server_key_revoke: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 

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
**200** | Removed |  -  |
**404** | MCP server not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_mcp_servers_tools_approve**
> AdminMcpServersToolsApproveResponse admin_mcp_servers_tools_approve(org_id, server_id, admin_mcp_servers_tools_approve_request)

Approve tool definitions of an MCP server

Makes a waiting definition the approved one (the pin). Name each tool with the hash that you reviewed (`waiting_hash` from the tool list): if the server reported another definition in the meantime the call answers 409 and approves nothing. To approve everything that waits, send `"all": true` with `waiting_version` from the tool list that you reviewed: if anything was added to, changed in or taken out of the waiting list since then, the call answers 409 and approves nothing. A 409 carries `waiting_version` and `waiting` (name and hash of each waiting definition) as they are now.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_mcp_servers_tools_approve_request import AdminMcpServersToolsApproveRequest
from lumoauth_api_client.models.admin_mcp_servers_tools_approve_response import AdminMcpServersToolsApproveResponse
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
    api_instance = lumoauth_api_client.AdminMcpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 
    admin_mcp_servers_tools_approve_request = lumoauth_api_client.AdminMcpServersToolsApproveRequest() # AdminMcpServersToolsApproveRequest | 

    try:
        # Approve tool definitions of an MCP server
        api_response = api_instance.admin_mcp_servers_tools_approve(org_id, server_id, admin_mcp_servers_tools_approve_request)
        print("The response of AdminMcpApi->admin_mcp_servers_tools_approve:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminMcpApi->admin_mcp_servers_tools_approve: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 
 **admin_mcp_servers_tools_approve_request** | [**AdminMcpServersToolsApproveRequest**](AdminMcpServersToolsApproveRequest.md)|  | 

### Return type

[**AdminMcpServersToolsApproveResponse**](AdminMcpServersToolsApproveResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Approved. |  -  |
**400** | Neither tools nor all, all without waiting_version, or a malformed entry |  -  |
**404** | MCP server not found |  -  |
**409** | A named tool is unknown (&#x60;reason: unknown_tool&#x60;), its name can never be granted (&#x60;not_grantable&#x60;), its waiting definition has another hash now (&#x60;definition_changed&#x60;), or the waiting list is not the reviewed one (&#x60;inventory_changed&#x60;). Nothing was approved. The answer carries &#x60;waiting_version&#x60; and &#x60;waiting&#x60; as they are now. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_mcp_servers_tools_kind**
> MessageResponse admin_mcp_servers_tools_kind(org_id, server_id, admin_mcp_servers_tools_kind_request)

Set the kind of a tool of an MCP server

The kind (`read`, `write`, `execute`, `external`, `destructive` or `admin`) decides which rule of the per-tool grants applies to the tool. By default it is the kind that the name and the annotations of the tool suggested when its definition was approved. `kind: null` returns to that default. The list of tools shows the kind that they suggest now as `suggested_kind`.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_mcp_servers_tools_kind_request import AdminMcpServersToolsKindRequest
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
    api_instance = lumoauth_api_client.AdminMcpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 
    admin_mcp_servers_tools_kind_request = lumoauth_api_client.AdminMcpServersToolsKindRequest() # AdminMcpServersToolsKindRequest | 

    try:
        # Set the kind of a tool of an MCP server
        api_response = api_instance.admin_mcp_servers_tools_kind(org_id, server_id, admin_mcp_servers_tools_kind_request)
        print("The response of AdminMcpApi->admin_mcp_servers_tools_kind:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminMcpApi->admin_mcp_servers_tools_kind: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 
 **admin_mcp_servers_tools_kind_request** | [**AdminMcpServersToolsKindRequest**](AdminMcpServersToolsKindRequest.md)|  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Set |  -  |
**400** | Unknown kind |  -  |
**404** | MCP server or tool not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_mcp_servers_tools_list**
> AdminMcpServersToolsListResponse admin_mcp_servers_tools_list(org_id, server_id, include=include, state=state)

List the tools of an MCP server (tool inventory)

The tools that the MCP server reported, each with its state: `approved`, `new` (never approved) or `changed` (a definition that differs from the approved one waits). A tool whose name cannot be granted (`grantable: false`) stays `new`, has no `waiting_hash` and cannot be approved. `include=definitions` adds the approved and the waiting definition of each tool.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_mcp_servers_tools_list_response import AdminMcpServersToolsListResponse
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
    api_instance = lumoauth_api_client.AdminMcpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 
    include = 'include_example' # str |  (optional)
    state = 'state_example' # str | Only tools in this state. `waiting` = new or changed. (optional)

    try:
        # List the tools of an MCP server (tool inventory)
        api_response = api_instance.admin_mcp_servers_tools_list(org_id, server_id, include=include, state=state)
        print("The response of AdminMcpApi->admin_mcp_servers_tools_list:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminMcpApi->admin_mcp_servers_tools_list: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 
 **include** | **str**|  | [optional] 
 **state** | **str**| Only tools in this state. &#x60;waiting&#x60; &#x3D; new or changed. | [optional] 

### Return type

[**AdminMcpServersToolsListResponse**](AdminMcpServersToolsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The inventory. |  -  |
**404** | MCP server not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_mcp_servers_user_grants_list**
> AdminMcpServersUserGrantsListResponse admin_mcp_servers_user_grants_list(org_id, server_id)

List the people allowed to call tools of an MCP server

One entry per user with a grant of their own. People who are allowed through a group relation are not listed.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_mcp_servers_user_grants_list_response import AdminMcpServersUserGrantsListResponse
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
    api_instance = lumoauth_api_client.AdminMcpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 

    try:
        # List the people allowed to call tools of an MCP server
        api_response = api_instance.admin_mcp_servers_user_grants_list(org_id, server_id)
        print("The response of AdminMcpApi->admin_mcp_servers_user_grants_list:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminMcpApi->admin_mcp_servers_user_grants_list: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 

### Return type

[**AdminMcpServersUserGrantsListResponse**](AdminMcpServersUserGrantsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | One entry per user that holds a grant on the server. |  -  |
**404** | MCP server not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_mcp_servers_user_grants_remove**
> AdminMcpServersUserGrantsRemoveResponse admin_mcp_servers_user_grants_remove(org_id, server_id, user_id)

Remove every grant of a user on an MCP server

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_mcp_servers_user_grants_remove_response import AdminMcpServersUserGrantsRemoveResponse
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
    api_instance = lumoauth_api_client.AdminMcpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 
    user_id = 'user_id_example' # str | 

    try:
        # Remove every grant of a user on an MCP server
        api_response = api_instance.admin_mcp_servers_user_grants_remove(org_id, server_id, user_id)
        print("The response of AdminMcpApi->admin_mcp_servers_user_grants_remove:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminMcpApi->admin_mcp_servers_user_grants_remove: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 
 **user_id** | **str**|  | 

### Return type

[**AdminMcpServersUserGrantsRemoveResponse**](AdminMcpServersUserGrantsRemoveResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The user holds no grant of their own on the server. The same shape as after PUT. |  -  |
**404** | MCP server or user not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_mcp_servers_user_grants_set**
> AdminMcpServersUserGrantsSetResponse admin_mcp_servers_user_grants_set(org_id, server_id, user_id, admin_mcp_servers_grants_set_request)

Set the tools of an MCP server that a user may call

Needs `agents.edit` and `zanzibar.create`; taking a grant away with it also needs `zanzibar.delete`.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_mcp_servers_grants_set_request import AdminMcpServersGrantsSetRequest
from lumoauth_api_client.models.admin_mcp_servers_user_grants_set_response import AdminMcpServersUserGrantsSetResponse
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
    api_instance = lumoauth_api_client.AdminMcpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 
    user_id = 'user_id_example' # str | 
    admin_mcp_servers_grants_set_request = lumoauth_api_client.AdminMcpServersGrantsSetRequest() # AdminMcpServersGrantsSetRequest | 

    try:
        # Set the tools of an MCP server that a user may call
        api_response = api_instance.admin_mcp_servers_user_grants_set(org_id, server_id, user_id, admin_mcp_servers_grants_set_request)
        print("The response of AdminMcpApi->admin_mcp_servers_user_grants_set:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminMcpApi->admin_mcp_servers_user_grants_set: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 
 **user_id** | **str**|  | 
 **admin_mcp_servers_grants_set_request** | [**AdminMcpServersGrantsSetRequest**](AdminMcpServersGrantsSetRequest.md)|  | 

### Return type

[**AdminMcpServersUserGrantsSetResponse**](AdminMcpServersUserGrantsSetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The user&#39;s grants on the server after the change. |  -  |
**400** | Neither tools nor all_tools sent, tools is not a list of names, a name contains / : # or *, is empty or too long, or more than 200 names |  -  |
**404** | MCP server or user not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **patch_admin_mcp_servers_update**
> AdminMcpServersCreateResponse patch_admin_mcp_servers_update(org_id, server_id, mcp_server_write)

Update an MCP server

Only the fields that are sent change; each is judged as on create. `resource_uri` cannot be changed (400): register a new server for another address. Changes apply to the next token request.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_mcp_servers_create_response import AdminMcpServersCreateResponse
from lumoauth_api_client.models.mcp_server_write import McpServerWrite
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
    api_instance = lumoauth_api_client.AdminMcpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 
    mcp_server_write = lumoauth_api_client.McpServerWrite() # McpServerWrite | 

    try:
        # Update an MCP server
        api_response = api_instance.patch_admin_mcp_servers_update(org_id, server_id, mcp_server_write)
        print("The response of AdminMcpApi->patch_admin_mcp_servers_update:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminMcpApi->patch_admin_mcp_servers_update: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 
 **mcp_server_write** | [**McpServerWrite**](McpServerWrite.md)|  | 

### Return type

[**AdminMcpServersCreateResponse**](AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Updated MCP server |  -  |
**400** | resource_uri changed, a switch that is not a JSON boolean, or a field that cannot be set (include_scope_in_challenge, bearer_methods_supported) |  -  |
**404** | MCP server not found |  -  |
**422** | validation_error |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **put_admin_mcp_servers_update**
> AdminMcpServersCreateResponse put_admin_mcp_servers_update(org_id, server_id, mcp_server_write)

Update an MCP server (same as PATCH: only the fields that are sent change)

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_mcp_servers_create_response import AdminMcpServersCreateResponse
from lumoauth_api_client.models.mcp_server_write import McpServerWrite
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
    api_instance = lumoauth_api_client.AdminMcpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 
    mcp_server_write = lumoauth_api_client.McpServerWrite() # McpServerWrite | 

    try:
        # Update an MCP server (same as PATCH: only the fields that are sent change)
        api_response = api_instance.put_admin_mcp_servers_update(org_id, server_id, mcp_server_write)
        print("The response of AdminMcpApi->put_admin_mcp_servers_update:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminMcpApi->put_admin_mcp_servers_update: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 
 **mcp_server_write** | [**McpServerWrite**](McpServerWrite.md)|  | 

### Return type

[**AdminMcpServersCreateResponse**](AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Updated MCP server |  -  |
**400** | resource_uri changed, or a field that cannot be set |  -  |
**404** | MCP server not found |  -  |
**422** | validation_error |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

