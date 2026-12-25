# \McpApi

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



## get_protected_resource_metadata

> models::ProtectedResourceMetadata get_protected_resource_metadata(org_id, server_id)
MCP server protected resource metadata (RFC 9728)

Public discovery document for one MCP server, served both under the organization prefix and at the root-level well-known suffix form (MCP 2026-07-28). Cacheable for one minute (Cache-Control: public, max-age=60).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |

### Return type

[**models::ProtectedResourceMetadata**](ProtectedResourceMetadata.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_protected_resource_metadata_root

> models::GetProtectedResourceMetadataRoot200Response get_protected_resource_metadata_root(org_id)
Organization-level protected resource metadata (RFC 9728)

Root fallback: with exactly one protected MCP server its metadata document is returned directly; with several, a list of resources pointing at their per-server metadata URLs. Public and cacheable (one server: max-age=60; a list: max-age=3600).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |

### Return type

[**models::GetProtectedResourceMetadataRoot200Response**](getProtectedResourceMetadataRoot_200_response.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_server

> models::GetServerResponse get_server(org_id, server_id)
REST API: Get a specific MCP server.

Management endpoint — requires tenant admin authentication.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |

### Return type

[**models::GetServerResponse**](GetServerResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_server_challenge

> models::GetServerChallengeResponse get_server_challenge(org_id, server_id)
Simulated MCP server authorization challenge

Test endpoint that behaves like the MCP server's protected endpoint: validates the presented Bearer / DPoP access token (audience, scopes, DPoP binding) or answers the MCP-spec 401 challenge pointing at the protected resource metadata.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |

### Return type

[**models::GetServerChallengeResponse**](GetServerChallengeResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_servers

> models::ListServersResponse list_servers(org_id)
REST API: List MCP servers for a tenant.

Management endpoint — requires tenant admin authentication.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |

### Return type

[**models::ListServersResponse**](ListServersResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## mcp_server_runtime_config

> models::McpServerRuntimeConfigResponse mcp_server_runtime_config(org_id, server_id)
Runtime configuration of an MCP server (server key)

Called by the MCP server with an assertion signed by its server key. Returns the registration as it is now (status, Require DPoP, scopes), how long a stop check may be reused, the rules for per-tool grants and the approved tool definitions. The LumoAuth MCP packages read it at start-up and every 60 seconds, so a changed setting applies without a restart.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |

### Return type

[**models::McpServerRuntimeConfigResponse**](McpServerRuntimeConfigResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## mcp_server_runtime_events

> models::McpServerRuntimeEventsResponse mcp_server_runtime_events(org_id, server_id, mcp_server_runtime_events_request)
Report refused requests and the outcomes of tool calls (server key)

Called by the MCP server with an assertion signed by its server key; the assertion is accepted once. Two kinds of event. `request_refused` is a count of requests that the server refused by itself (no token, an invalid token, a tool that is not approved), so that the refusal appears in the audit log. `tool_outcome` says what happened to a tool call that LumoAuth allowed: it names the `action_id` from the response header `Lumo-Action-Id` of the decision and is stored as an action record with `reported.by = mcp_server`. An outcome is accepted only for a decision that allowed a call of this tool at this server. No caller data, arguments, results or error messages are accepted. At most 100 events per call, of which at most 20 `request_refused`.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |
**mcp_server_runtime_events_request** | [**McpServerRuntimeEventsRequest**](McpServerRuntimeEventsRequest.md) |  | [required] |

### Return type

[**models::McpServerRuntimeEventsResponse**](McpServerRuntimeEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## mcp_server_runtime_token_status

> models::McpServerRuntimeTokenStatusResponse mcp_server_runtime_token_status(org_id, server_id, mcp_server_runtime_token_status_request)
Whether an access token may still be used at an MCP server (server key)

The stop check. Called by the MCP server with an assertion signed by its server key, for an access token that a caller presented to it. LumoAuth answers whether the token is still valid for this server and whether the account, the agent and the application that it names are still active. The MCP packages ask before a state-changing tool runs and reuse a positive answer for at most 5 seconds (60 seconds for read-only calls).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |
**mcp_server_runtime_token_status_request** | [**McpServerRuntimeTokenStatusRequest**](McpServerRuntimeTokenStatusRequest.md) |  | [required] |

### Return type

[**models::McpServerRuntimeTokenStatusResponse**](McpServerRuntimeTokenStatusResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## mcp_server_runtime_tools

> models::McpServerRuntimeToolsResponse mcp_server_runtime_tools(org_id, server_id, mcp_server_runtime_tools_request)
Report the tools that an MCP server serves (server key)

Called by the MCP server with an assertion signed by its server key. LumoAuth stores each definition, computes its hash and compares it with the approved one. The first complete report of a server pins what it lists. After that a new tool or a changed definition waits for an administrator; this call cannot approve anything. At most 500 tools, 64 KiB per definition, 2 MiB per request and 20 reports a minute per server.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |
**mcp_server_runtime_tools_request** | [**McpServerRuntimeToolsRequest**](McpServerRuntimeToolsRequest.md) |  | [required] |

### Return type

[**models::McpServerRuntimeToolsResponse**](McpServerRuntimeToolsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## mcp_server_tool_authorize

> models::McpServerToolAuthorizeResponse mcp_server_tool_authorize(org_id, server_id, mcp_server_tool_authorize_request)
Per-tool authorization for an MCP server (server credential)

Called by the MCP server as itself: with an assertion signed by its server key, or with its own client-credentials access token (scope mcp:authorize; the client must be listed in the server's tool_authorizer_client_ids). The body names the caller that the server already verified. The server never forwards the caller's token. With `tool` the call decides one tool, writes an audit entry and counts the call against the limit rules for the action `mcp:<server id>:<tool>` when an agent makes it; the response header `Lumo-Action-Id` names the decision. An assertion of the server key is accepted once on this form. With `tools` (at most 200 names) it decides several for a tool list, counts nothing and writes at most one audit entry in ten minutes about the tools that were left out.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |
**mcp_server_tool_authorize_request** | [**McpServerToolAuthorizeRequest**](McpServerToolAuthorizeRequest.md) |  | [required] |

### Return type

[**models::McpServerToolAuthorizeResponse**](McpServerToolAuthorizeResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## post_server_challenge

> models::GetServerChallengeResponse post_server_challenge(org_id, server_id)
Simulated MCP server authorization challenge (POST)

Identical to GET; the HTTP method is only recorded in the audit trail.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |

### Return type

[**models::GetServerChallengeResponse**](GetServerChallengeResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

