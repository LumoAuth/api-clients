# McpAPI

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**getProtectedResourceMetadata**](McpAPI.md#getprotectedresourcemetadata) | **GET** /orgs/{orgId}/api/v1/.well-known/oauth-protected-resource/mcp/{serverId} | MCP server protected resource metadata (RFC 9728)
[**getProtectedResourceMetadataRoot**](McpAPI.md#getprotectedresourcemetadataroot) | **GET** /orgs/{orgId}/api/v1/.well-known/oauth-protected-resource | Organization-level protected resource metadata (RFC 9728)
[**getServer**](McpAPI.md#getserver) | **GET** /orgs/{orgId}/api/v1/mcp/servers/{serverId} | REST API: Get a specific MCP server.
[**getServerChallenge**](McpAPI.md#getserverchallenge) | **GET** /orgs/{orgId}/api/v1/mcp/{serverId}/challenge | Simulated MCP server authorization challenge
[**listServers**](McpAPI.md#listservers) | **GET** /orgs/{orgId}/api/v1/mcp/servers | REST API: List MCP servers for a tenant.
[**mcpServerRuntimeConfig**](McpAPI.md#mcpserverruntimeconfig) | **GET** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/config | Runtime configuration of an MCP server (server key)
[**mcpServerRuntimeEvents**](McpAPI.md#mcpserverruntimeevents) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/events | Report refused requests and the outcomes of tool calls (server key)
[**mcpServerRuntimeTokenStatus**](McpAPI.md#mcpserverruntimetokenstatus) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/token-status | Whether an access token may still be used at an MCP server (server key)
[**mcpServerRuntimeTools**](McpAPI.md#mcpserverruntimetools) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/tools | Report the tools that an MCP server serves (server key)
[**mcpServerToolAuthorize**](McpAPI.md#mcpservertoolauthorize) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/tools/authorize | Per-tool authorization for an MCP server (server credential)
[**postServerChallenge**](McpAPI.md#postserverchallenge) | **POST** /orgs/{orgId}/api/v1/mcp/{serverId}/challenge | Simulated MCP server authorization challenge (POST)


# **getProtectedResourceMetadata**
```swift
    open class func getProtectedResourceMetadata(orgId: String, serverId: String, completion: @escaping (_ data: ProtectedResourceMetadata?, _ error: Error?) -> Void)
```

MCP server protected resource metadata (RFC 9728)

Public discovery document for one MCP server, served both under the organization prefix and at the root-level well-known suffix form (MCP 2026-07-28). Cacheable for one minute (Cache-Control: public, max-age=60).

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 

// MCP server protected resource metadata (RFC 9728)
McpAPI.getProtectedResourceMetadata(orgId: orgId, serverId: serverId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **serverId** | **String** |  | 

### Return type

[**ProtectedResourceMetadata**](ProtectedResourceMetadata.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getProtectedResourceMetadataRoot**
```swift
    open class func getProtectedResourceMetadataRoot(orgId: String, completion: @escaping (_ data: GetProtectedResourceMetadataRoot200Response?, _ error: Error?) -> Void)
```

Organization-level protected resource metadata (RFC 9728)

Root fallback: with exactly one protected MCP server its metadata document is returned directly; with several, a list of resources pointing at their per-server metadata URLs. Public and cacheable (one server: max-age=60; a list: max-age=3600).

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 

// Organization-level protected resource metadata (RFC 9728)
McpAPI.getProtectedResourceMetadataRoot(orgId: orgId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 

### Return type

[**GetProtectedResourceMetadataRoot200Response**](GetProtectedResourceMetadataRoot200Response.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getServer**
```swift
    open class func getServer(orgId: String, serverId: String, completion: @escaping (_ data: GetServerResponse?, _ error: Error?) -> Void)
```

REST API: Get a specific MCP server.

Management endpoint — requires tenant admin authentication.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 

// REST API: Get a specific MCP server.
McpAPI.getServer(orgId: orgId, serverId: serverId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **serverId** | **String** |  | 

### Return type

[**GetServerResponse**](GetServerResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getServerChallenge**
```swift
    open class func getServerChallenge(orgId: String, serverId: String, completion: @escaping (_ data: GetServerChallengeResponse?, _ error: Error?) -> Void)
```

Simulated MCP server authorization challenge

Test endpoint that behaves like the MCP server's protected endpoint: validates the presented Bearer / DPoP access token (audience, scopes, DPoP binding) or answers the MCP-spec 401 challenge pointing at the protected resource metadata.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 

// Simulated MCP server authorization challenge
McpAPI.getServerChallenge(orgId: orgId, serverId: serverId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **serverId** | **String** |  | 

### Return type

[**GetServerChallengeResponse**](GetServerChallengeResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **listServers**
```swift
    open class func listServers(orgId: String, completion: @escaping (_ data: ListServersResponse?, _ error: Error?) -> Void)
```

REST API: List MCP servers for a tenant.

Management endpoint — requires tenant admin authentication.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 

// REST API: List MCP servers for a tenant.
McpAPI.listServers(orgId: orgId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 

### Return type

[**ListServersResponse**](ListServersResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **mcpServerRuntimeConfig**
```swift
    open class func mcpServerRuntimeConfig(orgId: String, serverId: String, completion: @escaping (_ data: McpServerRuntimeConfigResponse?, _ error: Error?) -> Void)
```

Runtime configuration of an MCP server (server key)

Called by the MCP server with an assertion signed by its server key. Returns the registration as it is now (status, Require DPoP, scopes), how long a stop check may be reused, the rules for per-tool grants and the approved tool definitions. The LumoAuth MCP packages read it at start-up and every 60 seconds, so a changed setting applies without a restart.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 

// Runtime configuration of an MCP server (server key)
McpAPI.mcpServerRuntimeConfig(orgId: orgId, serverId: serverId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **serverId** | **String** |  | 

### Return type

[**McpServerRuntimeConfigResponse**](McpServerRuntimeConfigResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **mcpServerRuntimeEvents**
```swift
    open class func mcpServerRuntimeEvents(orgId: String, serverId: String, mcpServerRuntimeEventsRequest: McpServerRuntimeEventsRequest, completion: @escaping (_ data: McpServerRuntimeEventsResponse?, _ error: Error?) -> Void)
```

Report refused requests and the outcomes of tool calls (server key)

Called by the MCP server with an assertion signed by its server key; the assertion is accepted once. Two kinds of event. `request_refused` is a count of requests that the server refused by itself (no token, an invalid token, a tool that is not approved), so that the refusal appears in the audit log. `tool_outcome` says what happened to a tool call that LumoAuth allowed: it names the `action_id` from the response header `Lumo-Action-Id` of the decision and is stored as an action record with `reported.by = mcp_server`. An outcome is accepted only for a decision that allowed a call of this tool at this server. No caller data, arguments, results or error messages are accepted. At most 100 events per call, of which at most 20 `request_refused`.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 
let mcpServerRuntimeEventsRequest = McpServerRuntimeEventsRequest(events: [McpServerRuntimeEventsRequestEventsItem(type: "type_example", reason: "reason_example", tool: "tool_example", count: 123, actionId: "actionId_example", outcome: "outcome_example", durationMs: 123, errorCode: "errorCode_example")]) // McpServerRuntimeEventsRequest | 

// Report refused requests and the outcomes of tool calls (server key)
McpAPI.mcpServerRuntimeEvents(orgId: orgId, serverId: serverId, mcpServerRuntimeEventsRequest: mcpServerRuntimeEventsRequest) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **serverId** | **String** |  | 
 **mcpServerRuntimeEventsRequest** | [**McpServerRuntimeEventsRequest**](McpServerRuntimeEventsRequest.md) |  | 

### Return type

[**McpServerRuntimeEventsResponse**](McpServerRuntimeEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **mcpServerRuntimeTokenStatus**
```swift
    open class func mcpServerRuntimeTokenStatus(orgId: String, serverId: String, mcpServerRuntimeTokenStatusRequest: McpServerRuntimeTokenStatusRequest, completion: @escaping (_ data: McpServerRuntimeTokenStatusResponse?, _ error: Error?) -> Void)
```

Whether an access token may still be used at an MCP server (server key)

The stop check. Called by the MCP server with an assertion signed by its server key, for an access token that a caller presented to it. LumoAuth answers whether the token is still valid for this server and whether the account, the agent and the application that it names are still active. The MCP packages ask before a state-changing tool runs and reuse a positive answer for at most 5 seconds (60 seconds for read-only calls).

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 
let mcpServerRuntimeTokenStatusRequest = McpServerRuntimeTokenStatusRequest(token: "token_example") // McpServerRuntimeTokenStatusRequest | 

// Whether an access token may still be used at an MCP server (server key)
McpAPI.mcpServerRuntimeTokenStatus(orgId: orgId, serverId: serverId, mcpServerRuntimeTokenStatusRequest: mcpServerRuntimeTokenStatusRequest) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **serverId** | **String** |  | 
 **mcpServerRuntimeTokenStatusRequest** | [**McpServerRuntimeTokenStatusRequest**](McpServerRuntimeTokenStatusRequest.md) |  | 

### Return type

[**McpServerRuntimeTokenStatusResponse**](McpServerRuntimeTokenStatusResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **mcpServerRuntimeTools**
```swift
    open class func mcpServerRuntimeTools(orgId: String, serverId: String, mcpServerRuntimeToolsRequest: McpServerRuntimeToolsRequest, completion: @escaping (_ data: McpServerRuntimeToolsResponse?, _ error: Error?) -> Void)
```

Report the tools that an MCP server serves (server key)

Called by the MCP server with an assertion signed by its server key. LumoAuth stores each definition, computes its hash and compares it with the approved one. The first complete report of a server pins what it lists. After that a new tool or a changed definition waits for an administrator; this call cannot approve anything. At most 500 tools, 64 KiB per definition, 2 MiB per request and 20 reports a minute per server.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 
let mcpServerRuntimeToolsRequest = McpServerRuntimeToolsRequest(tools: [McpServerRuntimeToolsRequestToolsItem(definition: 123, hash: "hash_example")], complete: false, client: McpServerRuntimeToolsRequestClient(name: "name_example", version: "version_example")) // McpServerRuntimeToolsRequest | 

// Report the tools that an MCP server serves (server key)
McpAPI.mcpServerRuntimeTools(orgId: orgId, serverId: serverId, mcpServerRuntimeToolsRequest: mcpServerRuntimeToolsRequest) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **serverId** | **String** |  | 
 **mcpServerRuntimeToolsRequest** | [**McpServerRuntimeToolsRequest**](McpServerRuntimeToolsRequest.md) |  | 

### Return type

[**McpServerRuntimeToolsResponse**](McpServerRuntimeToolsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **mcpServerToolAuthorize**
```swift
    open class func mcpServerToolAuthorize(orgId: String, serverId: String, mcpServerToolAuthorizeRequest: McpServerToolAuthorizeRequest, completion: @escaping (_ data: McpServerToolAuthorizeResponse?, _ error: Error?) -> Void)
```

Per-tool authorization for an MCP server (server credential)

Called by the MCP server as itself: with an assertion signed by its server key, or with its own client-credentials access token (scope mcp:authorize; the client must be listed in the server's tool_authorizer_client_ids). The body names the caller that the server already verified. The server never forwards the caller's token. With `tool` the call decides one tool, writes an audit entry and counts the call against the limit rules for the action `mcp:<server id>:<tool>` when an agent makes it; the response header `Lumo-Action-Id` names the decision. An assertion of the server key is accepted once on this form. With `tools` (at most 200 names) it decides several for a tool list, counts nothing and writes at most one audit entry in ten minutes about the tools that were left out.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 
let mcpServerToolAuthorizeRequest = McpServerToolAuthorizeRequest(subject: McpServerToolAuthorizeRequestSubject(type: "type_example", id: "id_example"), tool: "tool_example", tools: ["tools_example"], approval: "approval_example", onBehalfOf: "onBehalfOf_example", actor: McpServerToolAuthorizeRequestActor(type: "type_example", id: "id_example"), amount: "amount_example", currency: "currency_example", taskId: "taskId_example") // McpServerToolAuthorizeRequest | 

// Per-tool authorization for an MCP server (server credential)
McpAPI.mcpServerToolAuthorize(orgId: orgId, serverId: serverId, mcpServerToolAuthorizeRequest: mcpServerToolAuthorizeRequest) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **serverId** | **String** |  | 
 **mcpServerToolAuthorizeRequest** | [**McpServerToolAuthorizeRequest**](McpServerToolAuthorizeRequest.md) |  | 

### Return type

[**McpServerToolAuthorizeResponse**](McpServerToolAuthorizeResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **postServerChallenge**
```swift
    open class func postServerChallenge(orgId: String, serverId: String, completion: @escaping (_ data: GetServerChallengeResponse?, _ error: Error?) -> Void)
```

Simulated MCP server authorization challenge (POST)

Identical to GET; the HTTP method is only recorded in the audit trail.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 

// Simulated MCP server authorization challenge (POST)
McpAPI.postServerChallenge(orgId: orgId, serverId: serverId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **serverId** | **String** |  | 

### Return type

[**GetServerChallengeResponse**](GetServerChallengeResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

