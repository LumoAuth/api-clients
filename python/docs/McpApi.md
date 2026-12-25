# lumoauth_api_client.McpApi

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_protected_resource_metadata**](McpApi.md#get_protected_resource_metadata) | **GET** /orgs/{orgId}/api/v1/.well-known/oauth-protected-resource/mcp/{serverId} | MCP server protected resource metadata (RFC 9728)
[**get_protected_resource_metadata_root**](McpApi.md#get_protected_resource_metadata_root) | **GET** /orgs/{orgId}/api/v1/.well-known/oauth-protected-resource | Organization-level protected resource metadata (RFC 9728)
[**get_server**](McpApi.md#get_server) | **GET** /orgs/{orgId}/api/v1/mcp/servers/{serverId} | REST API: Get a specific MCP server.
[**get_server_challenge**](McpApi.md#get_server_challenge) | **GET** /orgs/{orgId}/api/v1/mcp/{serverId}/challenge | Simulated MCP server authorization challenge
[**list_servers**](McpApi.md#list_servers) | **GET** /orgs/{orgId}/api/v1/mcp/servers | REST API: List MCP servers for a tenant.
[**mcp_server_runtime_config**](McpApi.md#mcp_server_runtime_config) | **GET** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/config | Runtime configuration of an MCP server (server key)
[**mcp_server_runtime_events**](McpApi.md#mcp_server_runtime_events) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/events | Report refused requests and the outcomes of tool calls (server key)
[**mcp_server_runtime_token_status**](McpApi.md#mcp_server_runtime_token_status) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/token-status | Whether an access token may still be used at an MCP server (server key)
[**mcp_server_runtime_tools**](McpApi.md#mcp_server_runtime_tools) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/tools | Report the tools that an MCP server serves (server key)
[**mcp_server_tool_authorize**](McpApi.md#mcp_server_tool_authorize) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/tools/authorize | Per-tool authorization for an MCP server (server credential)
[**post_server_challenge**](McpApi.md#post_server_challenge) | **POST** /orgs/{orgId}/api/v1/mcp/{serverId}/challenge | Simulated MCP server authorization challenge (POST)


# **get_protected_resource_metadata**
> ProtectedResourceMetadata get_protected_resource_metadata(org_id, server_id)

MCP server protected resource metadata (RFC 9728)

Public discovery document for one MCP server, served both under the organization prefix and at the root-level well-known suffix form (MCP 2026-07-28). Cacheable for one minute (Cache-Control: public, max-age=60).

### Example


```python
import lumoauth_api_client
from lumoauth_api_client.models.protected_resource_metadata import ProtectedResourceMetadata
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)


# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.McpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 

    try:
        # MCP server protected resource metadata (RFC 9728)
        api_response = api_instance.get_protected_resource_metadata(org_id, server_id)
        print("The response of McpApi->get_protected_resource_metadata:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling McpApi->get_protected_resource_metadata: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 

### Return type

[**ProtectedResourceMetadata**](ProtectedResourceMetadata.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Protected resource metadata. scopes_supported only when the server declares scopes; the dpop_* members only when the server requires DPoP-bound tokens. Any additional admin-supplied metadata fields are merged in (they can never override resource, authorization_servers, bearer_methods_supported or scopes_supported). |  -  |
**404** | not_found — unknown organization, unknown / inactive MCP server, or an MCP server that checks no token (Public or stdio): such a server has no protected resource metadata. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_protected_resource_metadata_root**
> GetProtectedResourceMetadataRoot200Response get_protected_resource_metadata_root(org_id)

Organization-level protected resource metadata (RFC 9728)

Root fallback: with exactly one protected MCP server its metadata document is returned directly; with several, a list of resources pointing at their per-server metadata URLs. Public and cacheable (one server: max-age=60; a list: max-age=3600).

### Example


```python
import lumoauth_api_client
from lumoauth_api_client.models.get_protected_resource_metadata_root200_response import GetProtectedResourceMetadataRoot200Response
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)


# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.McpApi(api_client)
    org_id = 'org_id_example' # str | 

    try:
        # Organization-level protected resource metadata (RFC 9728)
        api_response = api_instance.get_protected_resource_metadata_root(org_id)
        print("The response of McpApi->get_protected_resource_metadata_root:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling McpApi->get_protected_resource_metadata_root: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 

### Return type

[**GetProtectedResourceMetadataRoot200Response**](GetProtectedResourceMetadataRoot200Response.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Either a single server&#39;s protected resource metadata (same shape as the per-server endpoint) or a resource list. |  -  |
**404** | not_found — unknown organization, or no protected MCP servers configured. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_server**
> GetServerResponse get_server(org_id, server_id)

REST API: Get a specific MCP server.

Management endpoint — requires tenant admin authentication.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.get_server_response import GetServerResponse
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
    api_instance = lumoauth_api_client.McpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 

    try:
        # REST API: Get a specific MCP server.
        api_response = api_instance.get_server(org_id, server_id)
        print("The response of McpApi->get_server:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling McpApi->get_server: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 

### Return type

[**GetServerResponse**](GetServerResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | A single MCP server with discovery metadata. |  -  |
**403** | Caller lacks the agents.view permission. |  -  |
**404** | Organization or MCP server not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_server_challenge**
> GetServerChallengeResponse get_server_challenge(org_id, server_id)

Simulated MCP server authorization challenge

Test endpoint that behaves like the MCP server's protected endpoint: validates the presented Bearer / DPoP access token (audience, scopes, DPoP binding) or answers the MCP-spec 401 challenge pointing at the protected resource metadata.

### Example

* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.get_server_challenge_response import GetServerChallengeResponse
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

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.McpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 

    try:
        # Simulated MCP server authorization challenge
        api_response = api_instance.get_server_challenge(org_id, server_id)
        print("The response of McpApi->get_server_challenge:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling McpApi->get_server_challenge: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 

### Return type

[**GetServerChallengeResponse**](GetServerChallengeResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The access token is valid for this MCP server, or the server checks no token. |  -  |
**400** | invalid_scope — the &#x60;scope&#x60; parameter holds a value that is not a scope token (RFC 6749 section 3.3). The value is not repeated. |  -  |
**401** | unauthorized / invalid_token with the MCP WWW-Authenticate challenge (resource_metadata, and scope whenever the server has scopes: its basic scopes, or its whole scope list when it names no basic scopes; never offline_access). A token is also invalid when the account, agent or application it was issued to is no longer active. |  * WWW-Authenticate -  <br>  |
**403** | insufficient_scope — the token lacks required scopes (listed in scope and in WWW-Authenticate). |  * WWW-Authenticate -  <br>  |
**404** | not_found — unknown organization, or unknown / inactive MCP server. |  -  |
**429** | too_many_requests (Retry-After header). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_servers**
> ListServersResponse list_servers(org_id)

REST API: List MCP servers for a tenant.

Management endpoint — requires tenant admin authentication.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.list_servers_response import ListServersResponse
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
    api_instance = lumoauth_api_client.McpApi(api_client)
    org_id = 'org_id_example' # str | 

    try:
        # REST API: List MCP servers for a tenant.
        api_response = api_instance.list_servers(org_id)
        print("The response of McpApi->list_servers:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling McpApi->list_servers: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 

### Return type

[**ListServersResponse**](ListServersResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | List of active MCP servers for the organization. |  -  |
**403** | Caller lacks the agents.view permission. |  -  |
**404** | Organization not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **mcp_server_runtime_config**
> McpServerRuntimeConfigResponse mcp_server_runtime_config(org_id, server_id)

Runtime configuration of an MCP server (server key)

Called by the MCP server with an assertion signed by its server key. Returns the registration as it is now (status, Require DPoP, scopes), how long a stop check may be reused, the rules for per-tool grants and the approved tool definitions. The LumoAuth MCP packages read it at start-up and every 60 seconds, so a changed setting applies without a restart.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.mcp_server_runtime_config_response import McpServerRuntimeConfigResponse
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
    api_instance = lumoauth_api_client.McpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 

    try:
        # Runtime configuration of an MCP server (server key)
        api_response = api_instance.mcp_server_runtime_config(org_id, server_id)
        print("The response of McpApi->mcp_server_runtime_config:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling McpApi->mcp_server_runtime_config: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 

### Return type

[**McpServerRuntimeConfigResponse**](McpServerRuntimeConfigResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The configuration. |  -  |
**401** | invalid_server_key |  -  |
**404** | not_found: unknown organization |  -  |
**429** | too_many_requests (Retry-After header) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **mcp_server_runtime_events**
> McpServerRuntimeEventsResponse mcp_server_runtime_events(org_id, server_id, mcp_server_runtime_events_request)

Report refused requests and the outcomes of tool calls (server key)

Called by the MCP server with an assertion signed by its server key; the assertion is accepted once. Two kinds of event. `request_refused` is a count of requests that the server refused by itself (no token, an invalid token, a tool that is not approved), so that the refusal appears in the audit log. `tool_outcome` says what happened to a tool call that LumoAuth allowed: it names the `action_id` from the response header `Lumo-Action-Id` of the decision and is stored as an action record with `reported.by = mcp_server`. An outcome is accepted only for a decision that allowed a call of this tool at this server. No caller data, arguments, results or error messages are accepted. At most 100 events per call, of which at most 20 `request_refused`.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.mcp_server_runtime_events_request import McpServerRuntimeEventsRequest
from lumoauth_api_client.models.mcp_server_runtime_events_response import McpServerRuntimeEventsResponse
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
    api_instance = lumoauth_api_client.McpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 
    mcp_server_runtime_events_request = lumoauth_api_client.McpServerRuntimeEventsRequest() # McpServerRuntimeEventsRequest | 

    try:
        # Report refused requests and the outcomes of tool calls (server key)
        api_response = api_instance.mcp_server_runtime_events(org_id, server_id, mcp_server_runtime_events_request)
        print("The response of McpApi->mcp_server_runtime_events:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling McpApi->mcp_server_runtime_events: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 
 **mcp_server_runtime_events_request** | [**McpServerRuntimeEventsRequest**](McpServerRuntimeEventsRequest.md)|  | 

### Return type

[**McpServerRuntimeEventsResponse**](McpServerRuntimeEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**202** | Recorded. |  -  |
**400** | invalid_request |  -  |
**401** | invalid_server_key, or assertion_used: this assertion was sent before. Sign a new one for each request. |  -  |
**429** | too_many_requests (Retry-After header) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **mcp_server_runtime_token_status**
> McpServerRuntimeTokenStatusResponse mcp_server_runtime_token_status(org_id, server_id, mcp_server_runtime_token_status_request)

Whether an access token may still be used at an MCP server (server key)

The stop check. Called by the MCP server with an assertion signed by its server key, for an access token that a caller presented to it. LumoAuth answers whether the token is still valid for this server and whether the account, the agent and the application that it names are still active. The MCP packages ask before a state-changing tool runs and reuse a positive answer for at most 5 seconds (60 seconds for read-only calls).

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.mcp_server_runtime_token_status_request import McpServerRuntimeTokenStatusRequest
from lumoauth_api_client.models.mcp_server_runtime_token_status_response import McpServerRuntimeTokenStatusResponse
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
    api_instance = lumoauth_api_client.McpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 
    mcp_server_runtime_token_status_request = lumoauth_api_client.McpServerRuntimeTokenStatusRequest() # McpServerRuntimeTokenStatusRequest | 

    try:
        # Whether an access token may still be used at an MCP server (server key)
        api_response = api_instance.mcp_server_runtime_token_status(org_id, server_id, mcp_server_runtime_token_status_request)
        print("The response of McpApi->mcp_server_runtime_token_status:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling McpApi->mcp_server_runtime_token_status: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 
 **mcp_server_runtime_token_status_request** | [**McpServerRuntimeTokenStatusRequest**](McpServerRuntimeTokenStatusRequest.md)|  | 

### Return type

[**McpServerRuntimeTokenStatusResponse**](McpServerRuntimeTokenStatusResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The answer. |  -  |
**400** | invalid_request |  -  |
**401** | invalid_server_key |  -  |
**429** | too_many_requests (Retry-After header) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **mcp_server_runtime_tools**
> McpServerRuntimeToolsResponse mcp_server_runtime_tools(org_id, server_id, mcp_server_runtime_tools_request)

Report the tools that an MCP server serves (server key)

Called by the MCP server with an assertion signed by its server key. LumoAuth stores each definition, computes its hash and compares it with the approved one. The first complete report of a server pins what it lists. After that a new tool or a changed definition waits for an administrator; this call cannot approve anything. At most 500 tools, 64 KiB per definition, 2 MiB per request and 20 reports a minute per server.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.mcp_server_runtime_tools_request import McpServerRuntimeToolsRequest
from lumoauth_api_client.models.mcp_server_runtime_tools_response import McpServerRuntimeToolsResponse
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
    api_instance = lumoauth_api_client.McpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 
    mcp_server_runtime_tools_request = lumoauth_api_client.McpServerRuntimeToolsRequest() # McpServerRuntimeToolsRequest | 

    try:
        # Report the tools that an MCP server serves (server key)
        api_response = api_instance.mcp_server_runtime_tools(org_id, server_id, mcp_server_runtime_tools_request)
        print("The response of McpApi->mcp_server_runtime_tools:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling McpApi->mcp_server_runtime_tools: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 
 **mcp_server_runtime_tools_request** | [**McpServerRuntimeToolsRequest**](McpServerRuntimeToolsRequest.md)|  | 

### Return type

[**McpServerRuntimeToolsResponse**](McpServerRuntimeToolsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | What LumoAuth recorded for each tool. |  -  |
**400** | invalid_request: the body is not a JSON object with a tools list |  -  |
**401** | invalid_server_key, or assertion_used: this assertion was sent before. Sign a new one for each request. |  -  |
**403** | server_inactive: the MCP server is switched off |  -  |
**413** | request_too_large |  -  |
**429** | too_many_requests (Retry-After header) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **mcp_server_tool_authorize**
> McpServerToolAuthorizeResponse mcp_server_tool_authorize(org_id, server_id, mcp_server_tool_authorize_request)

Per-tool authorization for an MCP server (server credential)

Called by the MCP server as itself: with an assertion signed by its server key, or with its own client-credentials access token (scope mcp:authorize; the client must be listed in the server's tool_authorizer_client_ids). The body names the caller that the server already verified. The server never forwards the caller's token. With `tool` the call decides one tool, writes an audit entry and counts the call against the limit rules for the action `mcp:<server id>:<tool>` when an agent makes it; the response header `Lumo-Action-Id` names the decision. An assertion of the server key is accepted once on this form. With `tools` (at most 200 names) it decides several for a tool list, counts nothing and writes at most one audit entry in ten minutes about the tools that were left out.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.mcp_server_tool_authorize_request import McpServerToolAuthorizeRequest
from lumoauth_api_client.models.mcp_server_tool_authorize_response import McpServerToolAuthorizeResponse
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
    api_instance = lumoauth_api_client.McpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 
    mcp_server_tool_authorize_request = lumoauth_api_client.McpServerToolAuthorizeRequest() # McpServerToolAuthorizeRequest | 

    try:
        # Per-tool authorization for an MCP server (server credential)
        api_response = api_instance.mcp_server_tool_authorize(org_id, server_id, mcp_server_tool_authorize_request)
        print("The response of McpApi->mcp_server_tool_authorize:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling McpApi->mcp_server_tool_authorize: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 
 **mcp_server_tool_authorize_request** | [**McpServerToolAuthorizeRequest**](McpServerToolAuthorizeRequest.md)|  | 

### Return type

[**McpServerToolAuthorizeResponse**](McpServerToolAuthorizeResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Allowed (single form), or the decisions (list form). |  -  |
**400** | invalid_request — malformed subject, tool, actor, amount, on_behalf_of or task_id (&#x60;field&#x60; names the member). |  -  |
**401** | invalid_token / invalid_server_key — no valid credential of this MCP server. assertion_used — the single form received an assertion that was sent before. |  -  |
**403** | Denied (allowed&#x3D;false; with reason limit_exceeded also limit, retry_after, message and the Retry-After header), or insufficient_scope / not an authorizer client of this server. |  -  |
**503** | temporarily_unavailable — a limit rule could not be counted. Do not run the tool. |  -  |
**404** | not_found — unknown organization, or unknown / inactive MCP server. |  -  |
**429** | too_many_requests (Retry-After header). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **post_server_challenge**
> GetServerChallengeResponse post_server_challenge(org_id, server_id)

Simulated MCP server authorization challenge (POST)

Identical to GET; the HTTP method is only recorded in the audit trail.

### Example

* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.get_server_challenge_response import GetServerChallengeResponse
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

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.McpApi(api_client)
    org_id = 'org_id_example' # str | 
    server_id = 'server_id_example' # str | 

    try:
        # Simulated MCP server authorization challenge (POST)
        api_response = api_instance.post_server_challenge(org_id, server_id)
        print("The response of McpApi->post_server_challenge:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling McpApi->post_server_challenge: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **server_id** | **str**|  | 

### Return type

[**GetServerChallengeResponse**](GetServerChallengeResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The access token is valid for this MCP server, or the server checks no token. |  -  |
**400** | invalid_scope — the &#x60;scope&#x60; parameter holds a value that is not a scope token (RFC 6749 section 3.3). The value is not repeated. |  -  |
**401** | unauthorized / invalid_token with the MCP WWW-Authenticate challenge (resource_metadata, and scope whenever the server has scopes: its basic scopes, or its whole scope list when it names no basic scopes; never offline_access). A token is also invalid when the account, agent or application it was issued to is no longer active. |  * WWW-Authenticate -  <br>  |
**403** | insufficient_scope — the token lacks required scopes (listed in scope and in WWW-Authenticate). |  * WWW-Authenticate -  <br>  |
**404** | not_found — unknown organization, or unknown / inactive MCP server. |  -  |
**429** | too_many_requests (Retry-After header). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

