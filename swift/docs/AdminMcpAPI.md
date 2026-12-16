# AdminMcpAPI

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**adminMcpServersCreate**](AdminMcpAPI.md#adminmcpserverscreate) | **POST** /orgs/{orgId}/api/v1/admin/mcp/servers | Register an MCP server
[**adminMcpServersDelete**](AdminMcpAPI.md#adminmcpserversdelete) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Delete an MCP server
[**adminMcpServersGet**](AdminMcpAPI.md#adminmcpserversget) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Get an MCP server
[**adminMcpServersGrantsList**](AdminMcpAPI.md#adminmcpserversgrantslist) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants | List the agents allowed to call tools of an MCP server
[**adminMcpServersGrantsRemove**](AdminMcpAPI.md#adminmcpserversgrantsremove) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/{agentId} | Remove every grant of an agent on an MCP server
[**adminMcpServersGrantsSet**](AdminMcpAPI.md#adminmcpserversgrantsset) | **PUT** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/{agentId} | Set the tools of an MCP server that an agent may call
[**adminMcpServersList**](AdminMcpAPI.md#adminmcpserverslist) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers | List MCP servers
[**adminMcpServersUserGrantsList**](AdminMcpAPI.md#adminmcpserversusergrantslist) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/users | List the people allowed to call tools of an MCP server
[**adminMcpServersUserGrantsRemove**](AdminMcpAPI.md#adminmcpserversusergrantsremove) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/users/{userId} | Remove every grant of a user on an MCP server
[**adminMcpServersUserGrantsSet**](AdminMcpAPI.md#adminmcpserversusergrantsset) | **PUT** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/users/{userId} | Set the tools of an MCP server that a user may call
[**patchAdminMcpServersUpdate**](AdminMcpAPI.md#patchadminmcpserversupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Update an MCP server
[**putAdminMcpServersUpdate**](AdminMcpAPI.md#putadminmcpserversupdate) | **PUT** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Update an MCP server (same as PATCH: only the fields that are sent change)


# **adminMcpServersCreate**
```swift
    open class func adminMcpServersCreate(orgId: String, mcpServerWrite: McpServerWrite, completion: @escaping (_ data: AdminMcpServersCreateResponse?, _ error: Error?) -> Void)
```

Register an MCP server

The `resource_uri` is stored and returned in canonical form: lower-case scheme and host, no default port, no trailing slash, no dot segments. Token requests match it in any equivalent spelling.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let mcpServerWrite = McpServerWrite(name: "name_example", resourceUri: "resourceUri_example", description: "description_example", endpointUrl: "endpointUrl_example", transport: "transport_example", authMode: "authMode_example", status: "status_example", scopesSupported: McpServerWrite_scopes_supported(), basicScopes: McpServerWrite_basic_scopes(), scopeDescriptions: "TODO", allowedClientIds: ["allowedClientIds_example"], toolAuthorizerClientIds: ["toolAuthorizerClientIds_example"], tokenLifetime: 123, requirePkce: false, requireResourceParam: false, requireDpop: false) // McpServerWrite | 

// Register an MCP server
AdminMcpAPI.adminMcpServersCreate(orgId: orgId, mcpServerWrite: mcpServerWrite) { (response, error) in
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
 **mcpServerWrite** | [**McpServerWrite**](McpServerWrite.md) |  | 

### Return type

[**AdminMcpServersCreateResponse**](AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminMcpServersDelete**
```swift
    open class func adminMcpServersDelete(orgId: String, serverId: String, completion: @escaping (_ data: MessageResponse?, _ error: Error?) -> Void)
```

Delete an MCP server

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 

// Delete an MCP server
AdminMcpAPI.adminMcpServersDelete(orgId: orgId, serverId: serverId) { (response, error) in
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

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminMcpServersGet**
```swift
    open class func adminMcpServersGet(orgId: String, serverId: String, completion: @escaping (_ data: AdminMcpServersGetResponse?, _ error: Error?) -> Void)
```

Get an MCP server

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 

// Get an MCP server
AdminMcpAPI.adminMcpServersGet(orgId: orgId, serverId: serverId) { (response, error) in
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

[**AdminMcpServersGetResponse**](AdminMcpServersGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminMcpServersGrantsList**
```swift
    open class func adminMcpServersGrantsList(orgId: String, serverId: String, agentId: String? = nil, completion: @escaping (_ data: AdminMcpServersGrantsListResponse?, _ error: Error?) -> Void)
```

List the agents allowed to call tools of an MCP server

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 
let agentId = "agentId_example" // String | Only the grants of this agent (agentId or numeric id). (optional)

// List the agents allowed to call tools of an MCP server
AdminMcpAPI.adminMcpServersGrantsList(orgId: orgId, serverId: serverId, agentId: agentId) { (response, error) in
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
 **agentId** | **String** | Only the grants of this agent (agentId or numeric id). | [optional] 

### Return type

[**AdminMcpServersGrantsListResponse**](AdminMcpServersGrantsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminMcpServersGrantsRemove**
```swift
    open class func adminMcpServersGrantsRemove(orgId: String, serverId: String, agentId: String, completion: @escaping (_ data: AdminMcpServersGrantsRemoveResponse?, _ error: Error?) -> Void)
```

Remove every grant of an agent on an MCP server

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 
let agentId = "agentId_example" // String | 

// Remove every grant of an agent on an MCP server
AdminMcpAPI.adminMcpServersGrantsRemove(orgId: orgId, serverId: serverId, agentId: agentId) { (response, error) in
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
 **agentId** | **String** |  | 

### Return type

[**AdminMcpServersGrantsRemoveResponse**](AdminMcpServersGrantsRemoveResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminMcpServersGrantsSet**
```swift
    open class func adminMcpServersGrantsSet(orgId: String, serverId: String, agentId: String, adminMcpServersGrantsSetRequest: AdminMcpServersGrantsSetRequest, completion: @escaping (_ data: AdminMcpServersGrantsSetResponse?, _ error: Error?) -> Void)
```

Set the tools of an MCP server that an agent may call

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 
let agentId = "agentId_example" // String | 
let adminMcpServersGrantsSetRequest = AdminMcpServersGrantsSetRequest(tools: ["tools_example"], allTools: false) // AdminMcpServersGrantsSetRequest | 

// Set the tools of an MCP server that an agent may call
AdminMcpAPI.adminMcpServersGrantsSet(orgId: orgId, serverId: serverId, agentId: agentId, adminMcpServersGrantsSetRequest: adminMcpServersGrantsSetRequest) { (response, error) in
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
 **agentId** | **String** |  | 
 **adminMcpServersGrantsSetRequest** | [**AdminMcpServersGrantsSetRequest**](AdminMcpServersGrantsSetRequest.md) |  | 

### Return type

[**AdminMcpServersGrantsSetResponse**](AdminMcpServersGrantsSetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminMcpServersList**
```swift
    open class func adminMcpServersList(orgId: String, page: Int? = nil, limit: Int? = nil, search: String? = nil, completion: @escaping (_ data: AdminMcpServersListResponse?, _ error: Error?) -> Void)
```

List MCP servers

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let page = 987 // Int | Page number. (optional) (default to 1)
let limit = 987 // Int | MCP servers per page (1 to 100). (optional) (default to 25)
let search = "search_example" // String | MCP servers whose name, server ID or resource URI contains this text (case-sensitive). (optional)

// List MCP servers
AdminMcpAPI.adminMcpServersList(orgId: orgId, page: page, limit: limit, search: search) { (response, error) in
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
 **page** | **Int** | Page number. | [optional] [default to 1]
 **limit** | **Int** | MCP servers per page (1 to 100). | [optional] [default to 25]
 **search** | **String** | MCP servers whose name, server ID or resource URI contains this text (case-sensitive). | [optional] 

### Return type

[**AdminMcpServersListResponse**](AdminMcpServersListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminMcpServersUserGrantsList**
```swift
    open class func adminMcpServersUserGrantsList(orgId: String, serverId: String, completion: @escaping (_ data: AdminMcpServersUserGrantsListResponse?, _ error: Error?) -> Void)
```

List the people allowed to call tools of an MCP server

One entry per user with a grant of their own. People who are allowed through a group relation are not listed.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 

// List the people allowed to call tools of an MCP server
AdminMcpAPI.adminMcpServersUserGrantsList(orgId: orgId, serverId: serverId) { (response, error) in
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

[**AdminMcpServersUserGrantsListResponse**](AdminMcpServersUserGrantsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminMcpServersUserGrantsRemove**
```swift
    open class func adminMcpServersUserGrantsRemove(orgId: String, serverId: String, userId: String, completion: @escaping (_ data: AdminMcpServersUserGrantsRemoveResponse?, _ error: Error?) -> Void)
```

Remove every grant of a user on an MCP server

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 
let userId = "userId_example" // String | 

// Remove every grant of a user on an MCP server
AdminMcpAPI.adminMcpServersUserGrantsRemove(orgId: orgId, serverId: serverId, userId: userId) { (response, error) in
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
 **userId** | **String** |  | 

### Return type

[**AdminMcpServersUserGrantsRemoveResponse**](AdminMcpServersUserGrantsRemoveResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminMcpServersUserGrantsSet**
```swift
    open class func adminMcpServersUserGrantsSet(orgId: String, serverId: String, userId: String, adminMcpServersGrantsSetRequest: AdminMcpServersGrantsSetRequest, completion: @escaping (_ data: AdminMcpServersUserGrantsSetResponse?, _ error: Error?) -> Void)
```

Set the tools of an MCP server that a user may call

Needs `agents.edit` and `zanzibar.create`; taking a grant away with it also needs `zanzibar.delete`.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 
let userId = "userId_example" // String | 
let adminMcpServersGrantsSetRequest = AdminMcpServersGrantsSetRequest(tools: ["tools_example"], allTools: false) // AdminMcpServersGrantsSetRequest | 

// Set the tools of an MCP server that a user may call
AdminMcpAPI.adminMcpServersUserGrantsSet(orgId: orgId, serverId: serverId, userId: userId, adminMcpServersGrantsSetRequest: adminMcpServersGrantsSetRequest) { (response, error) in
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
 **userId** | **String** |  | 
 **adminMcpServersGrantsSetRequest** | [**AdminMcpServersGrantsSetRequest**](AdminMcpServersGrantsSetRequest.md) |  | 

### Return type

[**AdminMcpServersUserGrantsSetResponse**](AdminMcpServersUserGrantsSetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **patchAdminMcpServersUpdate**
```swift
    open class func patchAdminMcpServersUpdate(orgId: String, serverId: String, mcpServerWrite: McpServerWrite, completion: @escaping (_ data: AdminMcpServersCreateResponse?, _ error: Error?) -> Void)
```

Update an MCP server

Only the fields that are sent change; each is judged as on create. `resource_uri` cannot be changed (400): register a new server for another address. Changes apply to the next token request.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 
let mcpServerWrite = McpServerWrite(name: "name_example", resourceUri: "resourceUri_example", description: "description_example", endpointUrl: "endpointUrl_example", transport: "transport_example", authMode: "authMode_example", status: "status_example", scopesSupported: McpServerWrite_scopes_supported(), basicScopes: McpServerWrite_basic_scopes(), scopeDescriptions: "TODO", allowedClientIds: ["allowedClientIds_example"], toolAuthorizerClientIds: ["toolAuthorizerClientIds_example"], tokenLifetime: 123, requirePkce: false, requireResourceParam: false, requireDpop: false) // McpServerWrite | 

// Update an MCP server
AdminMcpAPI.patchAdminMcpServersUpdate(orgId: orgId, serverId: serverId, mcpServerWrite: mcpServerWrite) { (response, error) in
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
 **mcpServerWrite** | [**McpServerWrite**](McpServerWrite.md) |  | 

### Return type

[**AdminMcpServersCreateResponse**](AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **putAdminMcpServersUpdate**
```swift
    open class func putAdminMcpServersUpdate(orgId: String, serverId: String, mcpServerWrite: McpServerWrite, completion: @escaping (_ data: AdminMcpServersCreateResponse?, _ error: Error?) -> Void)
```

Update an MCP server (same as PATCH: only the fields that are sent change)

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let serverId = "serverId_example" // String | 
let mcpServerWrite = McpServerWrite(name: "name_example", resourceUri: "resourceUri_example", description: "description_example", endpointUrl: "endpointUrl_example", transport: "transport_example", authMode: "authMode_example", status: "status_example", scopesSupported: McpServerWrite_scopes_supported(), basicScopes: McpServerWrite_basic_scopes(), scopeDescriptions: "TODO", allowedClientIds: ["allowedClientIds_example"], toolAuthorizerClientIds: ["toolAuthorizerClientIds_example"], tokenLifetime: 123, requirePkce: false, requireResourceParam: false, requireDpop: false) // McpServerWrite | 

// Update an MCP server (same as PATCH: only the fields that are sent change)
AdminMcpAPI.putAdminMcpServersUpdate(orgId: orgId, serverId: serverId, mcpServerWrite: mcpServerWrite) { (response, error) in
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
 **mcpServerWrite** | [**McpServerWrite**](McpServerWrite.md) |  | 

### Return type

[**AdminMcpServersCreateResponse**](AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

