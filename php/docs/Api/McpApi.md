# LumoAuth\ApiClient\McpApi

All URIs are relative to https://app.lumoauth.dev, except if the operation defines another base path.

| Method | HTTP request | Description |
| ------------- | ------------- | ------------- |
| [**getProtectedResourceMetadata()**](McpApi.md#getProtectedResourceMetadata) | **GET** /orgs/{orgId}/api/v1/.well-known/oauth-protected-resource/mcp/{serverId} | MCP server protected resource metadata (RFC 9728) |
| [**getProtectedResourceMetadataRoot()**](McpApi.md#getProtectedResourceMetadataRoot) | **GET** /orgs/{orgId}/api/v1/.well-known/oauth-protected-resource | Organization-level protected resource metadata (RFC 9728) |
| [**getServer()**](McpApi.md#getServer) | **GET** /orgs/{orgId}/api/v1/mcp/servers/{serverId} | REST API: Get a specific MCP server. |
| [**getServerChallenge()**](McpApi.md#getServerChallenge) | **GET** /orgs/{orgId}/api/v1/mcp/{serverId}/challenge | Simulated MCP server authorization challenge |
| [**listServers()**](McpApi.md#listServers) | **GET** /orgs/{orgId}/api/v1/mcp/servers | REST API: List MCP servers for a tenant. |
| [**mcpServerRuntimeConfig()**](McpApi.md#mcpServerRuntimeConfig) | **GET** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/config | Runtime configuration of an MCP server (server key) |
| [**mcpServerRuntimeEvents()**](McpApi.md#mcpServerRuntimeEvents) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/events | Report refused requests and the outcomes of tool calls (server key) |
| [**mcpServerRuntimeTokenStatus()**](McpApi.md#mcpServerRuntimeTokenStatus) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/token-status | Whether an access token may still be used at an MCP server (server key) |
| [**mcpServerRuntimeTools()**](McpApi.md#mcpServerRuntimeTools) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/tools | Report the tools that an MCP server serves (server key) |
| [**mcpServerToolAuthorize()**](McpApi.md#mcpServerToolAuthorize) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/tools/authorize | Per-tool authorization for an MCP server (server credential) |
| [**postServerChallenge()**](McpApi.md#postServerChallenge) | **POST** /orgs/{orgId}/api/v1/mcp/{serverId}/challenge | Simulated MCP server authorization challenge (POST) |


## `getProtectedResourceMetadata()`

```php
getProtectedResourceMetadata($orgId, $serverId): \LumoAuth\ApiClient\Model\ProtectedResourceMetadata
```

MCP server protected resource metadata (RFC 9728)

Public discovery document for one MCP server, served both under the organization prefix and at the root-level well-known suffix form (MCP 2026-07-28). Cacheable for one minute (Cache-Control: public, max-age=60).

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');



$apiInstance = new LumoAuth\ApiClient\Api\McpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client()
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string

try {
    $result = $apiInstance->getProtectedResourceMetadata($orgId, $serverId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling McpApi->getProtectedResourceMetadata: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\ProtectedResourceMetadata**](../Model/ProtectedResourceMetadata.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `getProtectedResourceMetadataRoot()`

```php
getProtectedResourceMetadataRoot($orgId): \LumoAuth\ApiClient\Model\GetProtectedResourceMetadataRoot200Response
```

Organization-level protected resource metadata (RFC 9728)

Root fallback: with exactly one protected MCP server its metadata document is returned directly; with several, a list of resources pointing at their per-server metadata URLs. Public and cacheable (one server: max-age=60; a list: max-age=3600).

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');



$apiInstance = new LumoAuth\ApiClient\Api\McpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client()
);
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->getProtectedResourceMetadataRoot($orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling McpApi->getProtectedResourceMetadataRoot: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\GetProtectedResourceMetadataRoot200Response**](../Model/GetProtectedResourceMetadataRoot200Response.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `getServer()`

```php
getServer($orgId, $serverId): \LumoAuth\ApiClient\Model\GetServerResponse
```

REST API: Get a specific MCP server.

Management endpoint — requires tenant admin authentication.

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\McpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string

try {
    $result = $apiInstance->getServer($orgId, $serverId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling McpApi->getServer: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\GetServerResponse**](../Model/GetServerResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `getServerChallenge()`

```php
getServerChallenge($orgId, $serverId): \LumoAuth\ApiClient\Model\GetServerChallengeResponse
```

Simulated MCP server authorization challenge

Test endpoint that behaves like the MCP server's protected endpoint: validates the presented Bearer / DPoP access token (audience, scopes, DPoP binding) or answers the MCP-spec 401 challenge pointing at the protected resource metadata.

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\McpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string

try {
    $result = $apiInstance->getServerChallenge($orgId, $serverId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling McpApi->getServerChallenge: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\GetServerChallengeResponse**](../Model/GetServerChallengeResponse.md)

### Authorization

[BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `listServers()`

```php
listServers($orgId): \LumoAuth\ApiClient\Model\ListServersResponse
```

REST API: List MCP servers for a tenant.

Management endpoint — requires tenant admin authentication.

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\McpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->listServers($orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling McpApi->listServers: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\ListServersResponse**](../Model/ListServersResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `mcpServerRuntimeConfig()`

```php
mcpServerRuntimeConfig($orgId, $serverId): \LumoAuth\ApiClient\Model\McpServerRuntimeConfigResponse
```

Runtime configuration of an MCP server (server key)

Called by the MCP server with an assertion signed by its server key. Returns the registration as it is now (status, Require DPoP, scopes), how long a stop check may be reused, the rules for per-tool grants and the approved tool definitions. The LumoAuth MCP packages read it at start-up and every 60 seconds, so a changed setting applies without a restart.

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\McpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string

try {
    $result = $apiInstance->mcpServerRuntimeConfig($orgId, $serverId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling McpApi->mcpServerRuntimeConfig: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\McpServerRuntimeConfigResponse**](../Model/McpServerRuntimeConfigResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `mcpServerRuntimeEvents()`

```php
mcpServerRuntimeEvents($orgId, $serverId, $mcpServerRuntimeEventsRequest): \LumoAuth\ApiClient\Model\McpServerRuntimeEventsResponse
```

Report refused requests and the outcomes of tool calls (server key)

Called by the MCP server with an assertion signed by its server key; the assertion is accepted once. Two kinds of event. `request_refused` is a count of requests that the server refused by itself (no token, an invalid token, a tool that is not approved), so that the refusal appears in the audit log. `tool_outcome` says what happened to a tool call that LumoAuth allowed: it names the `action_id` from the response header `Lumo-Action-Id` of the decision and is stored as an action record with `reported.by = mcp_server`. An outcome is accepted only for a decision that allowed a call of this tool at this server. No caller data, arguments, results or error messages are accepted. At most 100 events per call, of which at most 20 `request_refused`.

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\McpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string
$mcpServerRuntimeEventsRequest = new \LumoAuth\ApiClient\Model\McpServerRuntimeEventsRequest(); // \LumoAuth\ApiClient\Model\McpServerRuntimeEventsRequest

try {
    $result = $apiInstance->mcpServerRuntimeEvents($orgId, $serverId, $mcpServerRuntimeEventsRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling McpApi->mcpServerRuntimeEvents: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |
| **mcpServerRuntimeEventsRequest** | [**\LumoAuth\ApiClient\Model\McpServerRuntimeEventsRequest**](../Model/McpServerRuntimeEventsRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\McpServerRuntimeEventsResponse**](../Model/McpServerRuntimeEventsResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `mcpServerRuntimeTokenStatus()`

```php
mcpServerRuntimeTokenStatus($orgId, $serverId, $mcpServerRuntimeTokenStatusRequest): \LumoAuth\ApiClient\Model\McpServerRuntimeTokenStatusResponse
```

Whether an access token may still be used at an MCP server (server key)

The stop check. Called by the MCP server with an assertion signed by its server key, for an access token that a caller presented to it. LumoAuth answers whether the token is still valid for this server and whether the account, the agent and the application that it names are still active. The MCP packages ask before a state-changing tool runs and reuse a positive answer for at most 5 seconds (60 seconds for read-only calls).

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\McpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string
$mcpServerRuntimeTokenStatusRequest = new \LumoAuth\ApiClient\Model\McpServerRuntimeTokenStatusRequest(); // \LumoAuth\ApiClient\Model\McpServerRuntimeTokenStatusRequest

try {
    $result = $apiInstance->mcpServerRuntimeTokenStatus($orgId, $serverId, $mcpServerRuntimeTokenStatusRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling McpApi->mcpServerRuntimeTokenStatus: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |
| **mcpServerRuntimeTokenStatusRequest** | [**\LumoAuth\ApiClient\Model\McpServerRuntimeTokenStatusRequest**](../Model/McpServerRuntimeTokenStatusRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\McpServerRuntimeTokenStatusResponse**](../Model/McpServerRuntimeTokenStatusResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `mcpServerRuntimeTools()`

```php
mcpServerRuntimeTools($orgId, $serverId, $mcpServerRuntimeToolsRequest): \LumoAuth\ApiClient\Model\McpServerRuntimeToolsResponse
```

Report the tools that an MCP server serves (server key)

Called by the MCP server with an assertion signed by its server key. LumoAuth stores each definition, computes its hash and compares it with the approved one. The first complete report of a server pins what it lists. After that a new tool or a changed definition waits for an administrator; this call cannot approve anything. At most 500 tools, 64 KiB per definition, 2 MiB per request and 20 reports a minute per server.

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\McpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string
$mcpServerRuntimeToolsRequest = new \LumoAuth\ApiClient\Model\McpServerRuntimeToolsRequest(); // \LumoAuth\ApiClient\Model\McpServerRuntimeToolsRequest

try {
    $result = $apiInstance->mcpServerRuntimeTools($orgId, $serverId, $mcpServerRuntimeToolsRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling McpApi->mcpServerRuntimeTools: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |
| **mcpServerRuntimeToolsRequest** | [**\LumoAuth\ApiClient\Model\McpServerRuntimeToolsRequest**](../Model/McpServerRuntimeToolsRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\McpServerRuntimeToolsResponse**](../Model/McpServerRuntimeToolsResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `mcpServerToolAuthorize()`

```php
mcpServerToolAuthorize($orgId, $serverId, $mcpServerToolAuthorizeRequest): \LumoAuth\ApiClient\Model\McpServerToolAuthorizeResponse
```

Per-tool authorization for an MCP server (server credential)

Called by the MCP server as itself: with an assertion signed by its server key, or with its own client-credentials access token (scope mcp:authorize; the client must be listed in the server's tool_authorizer_client_ids). The body names the caller that the server already verified. The server never forwards the caller's token. With `tool` the call decides one tool, writes an audit entry and counts the call against the limit rules for the action `mcp:<server id>:<tool>` when an agent makes it; the response header `Lumo-Action-Id` names the decision. An assertion of the server key is accepted once on this form. With `tools` (at most 200 names) it decides several for a tool list, counts nothing and writes at most one audit entry in ten minutes about the tools that were left out.

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\McpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string
$mcpServerToolAuthorizeRequest = new \LumoAuth\ApiClient\Model\McpServerToolAuthorizeRequest(); // \LumoAuth\ApiClient\Model\McpServerToolAuthorizeRequest

try {
    $result = $apiInstance->mcpServerToolAuthorize($orgId, $serverId, $mcpServerToolAuthorizeRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling McpApi->mcpServerToolAuthorize: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |
| **mcpServerToolAuthorizeRequest** | [**\LumoAuth\ApiClient\Model\McpServerToolAuthorizeRequest**](../Model/McpServerToolAuthorizeRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\McpServerToolAuthorizeResponse**](../Model/McpServerToolAuthorizeResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `postServerChallenge()`

```php
postServerChallenge($orgId, $serverId): \LumoAuth\ApiClient\Model\GetServerChallengeResponse
```

Simulated MCP server authorization challenge (POST)

Identical to GET; the HTTP method is only recorded in the audit trail.

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\McpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string

try {
    $result = $apiInstance->postServerChallenge($orgId, $serverId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling McpApi->postServerChallenge: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\GetServerChallengeResponse**](../Model/GetServerChallengeResponse.md)

### Authorization

[BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)
