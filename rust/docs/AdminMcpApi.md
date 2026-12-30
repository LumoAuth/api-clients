# \AdminMcpApi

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



## admin_mcp_local_servers_ready

> models::AdminMcpLocalServersReadyResponse admin_mcp_local_servers_ready(org_id, admin_mcp_local_servers_ready_request)
Register an MCP server on localhost, or get a new key for it

Registers an MCP server whose Resource URI is a loopback address in local development mode, and returns its server key once. When the address is registered already and the server is in local development mode, the call changes no setting and returns a new key; the earlier key stays valid for 24 hours. `npx lumoauth dev` uses this call. A public address is registered with POST /admin/mcp/servers.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**admin_mcp_local_servers_ready_request** | [**AdminMcpLocalServersReadyRequest**](AdminMcpLocalServersReadyRequest.md) |  | [required] |

### Return type

[**models::AdminMcpLocalServersReadyResponse**](AdminMcpLocalServersReadyResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_mcp_servers_create

> models::AdminMcpServersCreateResponse admin_mcp_servers_create(org_id, mcp_server_write)
Register an MCP server

The `resource_uri` is stored and returned in canonical form: lower-case scheme and host, no default port, no trailing slash, no dot segments. Token requests match it in any equivalent spelling.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**mcp_server_write** | [**McpServerWrite**](McpServerWrite.md) |  | [required] |

### Return type

[**models::AdminMcpServersCreateResponse**](AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_mcp_servers_delete

> models::MessageResponse admin_mcp_servers_delete(org_id, server_id)
Delete an MCP server

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |

### Return type

[**models::MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_mcp_servers_get

> models::AdminMcpServersGetResponse admin_mcp_servers_get(org_id, server_id)
Get an MCP server

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |

### Return type

[**models::AdminMcpServersGetResponse**](AdminMcpServersGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_mcp_servers_grants_list

> models::AdminMcpServersGrantsListResponse admin_mcp_servers_grants_list(org_id, server_id, agent_id)
List the agents allowed to call tools of an MCP server

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |
**agent_id** | Option<**String**> | Only the grants of this agent (agentId or numeric id). |  |

### Return type

[**models::AdminMcpServersGrantsListResponse**](AdminMcpServersGrantsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_mcp_servers_grants_remove

> models::AdminMcpServersGrantsRemoveResponse admin_mcp_servers_grants_remove(org_id, server_id, agent_id)
Remove every grant of an agent on an MCP server

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |
**agent_id** | **String** |  | [required] |

### Return type

[**models::AdminMcpServersGrantsRemoveResponse**](AdminMcpServersGrantsRemoveResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_mcp_servers_grants_set

> models::AdminMcpServersGrantsSetResponse admin_mcp_servers_grants_set(org_id, server_id, agent_id, admin_mcp_servers_grants_set_request)
Set the tools of an MCP server that an agent may call

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |
**agent_id** | **String** |  | [required] |
**admin_mcp_servers_grants_set_request** | [**AdminMcpServersGrantsSetRequest**](AdminMcpServersGrantsSetRequest.md) |  | [required] |

### Return type

[**models::AdminMcpServersGrantsSetResponse**](AdminMcpServersGrantsSetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_mcp_servers_list

> models::AdminMcpServersListResponse admin_mcp_servers_list(org_id, page, limit, search)
List MCP servers

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**page** | Option<**i32**> | Page number. |  |[default to 1]
**limit** | Option<**i32**> | MCP servers per page (1 to 100). |  |[default to 25]
**search** | Option<**String**> | MCP servers whose name, server ID or resource URI contains this text (case-sensitive). |  |

### Return type

[**models::AdminMcpServersListResponse**](AdminMcpServersListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_mcp_servers_server_key_create

> models::AdminMcpServersServerKeyCreateResponse admin_mcp_servers_server_key_create(org_id, server_id, admin_mcp_servers_server_key_create_request)
Create or replace the server key of an MCP server

The server key is the credential with which the MCP server asks LumoAuth as itself: for the stop check before a tool runs, for per-tool decisions and to report its tools. Without a body LumoAuth creates an Ed25519 key pair, returns the private half once (`server_key`, for the environment value LUMOAUTH_MCP_SERVER_KEY) and stores only the public half. With `public_key` it registers a key pair that you created yourself. A key that this call replaces stays valid for 24 hours, so you can deploy the new one without a gap.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |
**admin_mcp_servers_server_key_create_request** | Option<[**AdminMcpServersServerKeyCreateRequest**](AdminMcpServersServerKeyCreateRequest.md)> |  |  |

### Return type

[**models::AdminMcpServersServerKeyCreateResponse**](AdminMcpServersServerKeyCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_mcp_servers_server_key_revoke

> models::MessageResponse admin_mcp_servers_server_key_revoke(org_id, server_id)
Remove every server key of an MCP server

After this the MCP server can no longer ask LumoAuth as itself. A server that still runs with the removed key then refuses tool calls until a new key is deployed.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |

### Return type

[**models::MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_mcp_servers_tools_approve

> models::AdminMcpServersToolsApproveResponse admin_mcp_servers_tools_approve(org_id, server_id, admin_mcp_servers_tools_approve_request)
Approve tool definitions of an MCP server

Makes a waiting definition the approved one (the pin). Name each tool with the hash that you reviewed (`waiting_hash` from the tool list): if the server reported another definition in the meantime the call answers 409 and approves nothing. To approve everything that waits, send `\"all\": true` with `waiting_version` from the tool list that you reviewed: if anything was added to, changed in or taken out of the waiting list since then, the call answers 409 and approves nothing. A 409 carries `waiting_version` and `waiting` (name and hash of each waiting definition) as they are now.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |
**admin_mcp_servers_tools_approve_request** | [**AdminMcpServersToolsApproveRequest**](AdminMcpServersToolsApproveRequest.md) |  | [required] |

### Return type

[**models::AdminMcpServersToolsApproveResponse**](AdminMcpServersToolsApproveResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_mcp_servers_tools_kind

> models::MessageResponse admin_mcp_servers_tools_kind(org_id, server_id, admin_mcp_servers_tools_kind_request)
Set the kind of a tool of an MCP server

The kind (`read`, `write`, `execute`, `external`, `destructive` or `admin`) decides which rule of the per-tool grants applies to the tool. By default it is the kind that the name and the annotations of the tool suggested when its definition was approved. `kind: null` returns to that default. The list of tools shows the kind that they suggest now as `suggested_kind`.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |
**admin_mcp_servers_tools_kind_request** | [**AdminMcpServersToolsKindRequest**](AdminMcpServersToolsKindRequest.md) |  | [required] |

### Return type

[**models::MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_mcp_servers_tools_list

> models::AdminMcpServersToolsListResponse admin_mcp_servers_tools_list(org_id, server_id, include, state)
List the tools of an MCP server (tool inventory)

The tools that the MCP server reported, each with its state: `approved`, `new` (never approved) or `changed` (a definition that differs from the approved one waits). A tool whose name cannot be granted (`grantable: false`) stays `new`, has no `waiting_hash` and cannot be approved. `include=definitions` adds the approved and the waiting definition of each tool.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |
**include** | Option<**String**> |  |  |
**state** | Option<**String**> | Only tools in this state. `waiting` = new or changed. |  |

### Return type

[**models::AdminMcpServersToolsListResponse**](AdminMcpServersToolsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_mcp_servers_user_grants_list

> models::AdminMcpServersUserGrantsListResponse admin_mcp_servers_user_grants_list(org_id, server_id)
List the people allowed to call tools of an MCP server

One entry per user with a grant of their own. People who are allowed through a group relation are not listed.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |

### Return type

[**models::AdminMcpServersUserGrantsListResponse**](AdminMcpServersUserGrantsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_mcp_servers_user_grants_remove

> models::AdminMcpServersUserGrantsRemoveResponse admin_mcp_servers_user_grants_remove(org_id, server_id, user_id)
Remove every grant of a user on an MCP server

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |
**user_id** | **String** |  | [required] |

### Return type

[**models::AdminMcpServersUserGrantsRemoveResponse**](AdminMcpServersUserGrantsRemoveResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_mcp_servers_user_grants_set

> models::AdminMcpServersUserGrantsSetResponse admin_mcp_servers_user_grants_set(org_id, server_id, user_id, admin_mcp_servers_grants_set_request)
Set the tools of an MCP server that a user may call

Needs `agents.edit` and `zanzibar.create`; taking a grant away with it also needs `zanzibar.delete`.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |
**user_id** | **String** |  | [required] |
**admin_mcp_servers_grants_set_request** | [**AdminMcpServersGrantsSetRequest**](AdminMcpServersGrantsSetRequest.md) |  | [required] |

### Return type

[**models::AdminMcpServersUserGrantsSetResponse**](AdminMcpServersUserGrantsSetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## patch_admin_mcp_servers_update

> models::AdminMcpServersCreateResponse patch_admin_mcp_servers_update(org_id, server_id, mcp_server_write)
Update an MCP server

Only the fields that are sent change; each is judged as on create. `resource_uri` cannot be changed (400): register a new server for another address. Changes apply to the next token request.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |
**mcp_server_write** | [**McpServerWrite**](McpServerWrite.md) |  | [required] |

### Return type

[**models::AdminMcpServersCreateResponse**](AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## put_admin_mcp_servers_update

> models::AdminMcpServersCreateResponse put_admin_mcp_servers_update(org_id, server_id, mcp_server_write)
Update an MCP server (same as PATCH: only the fields that are sent change)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**server_id** | **String** |  | [required] |
**mcp_server_write** | [**McpServerWrite**](McpServerWrite.md) |  | [required] |

### Return type

[**models::AdminMcpServersCreateResponse**](AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

