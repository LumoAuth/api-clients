# LumoAuth\ApiClient\AgentsApi

All URIs are relative to https://app.lumoauth.dev, except if the operation defines another base path.

| Method | HTTP request | Description |
| ------------- | ------------- | ------------- |
| [**actionRecordKeys()**](AgentsApi.md#actionRecordKeys) | **GET** /orgs/{orgId}/api/v1/.well-known/action-record-keys.json | Public keys of the signed action records |
| [**agentApprovalRedeem()**](AgentsApi.md#agentApprovalRedeem) | **POST** /orgs/{orgId}/api/v1/agents/me/approvals/{token}/redeem | Spend one use of an approved action, for one exact call. |
| [**agentsMeToolCalls()**](AgentsApi.md#agentsMeToolCalls) | **POST** /orgs/{orgId}/api/v1/agents/me/tool-calls | Report the tool calls that the agent&#39;s host gated |
| [**ask()**](AgentsApi.md#ask) | **POST** /orgs/{orgId}/api/v1/agents/ask | Agent-friendly permission check (Natural Language style) |
| [**attest()**](AgentsApi.md#attest) | **POST** /orgs/{orgId}/api/v1/agents/{agentId}/attest | Workload attestation: exchange a cloud OIDC token for an agent access token |
| [**authorizeMcp()**](AgentsApi.md#authorizeMcp) | **POST** /orgs/{orgId}/api/v1/agents/me/mcp/authorize | Per-MCP-tool authorization for the authenticated agent (dx B3). |
| [**createApproval()**](AgentsApi.md#createApproval) | **POST** /orgs/{orgId}/api/v1/agents/me/approvals |  |
| [**getAgentCard()**](AgentsApi.md#getAgentCard) | **GET** /orgs/{orgId}/api/v1/agents/{agentId}/agent-card | Signed A2A agent card |
| [**getApprovalStatus()**](AgentsApi.md#getApprovalStatus) | **GET** /orgs/{orgId}/api/v1/agents/me/approvals/{token}/status |  |
| [**getCurrentAgent()**](AgentsApi.md#getCurrentAgent) | **GET** /orgs/{orgId}/api/v1/agents/me | Get details about the currently authenticated agent |
| [**pollAgentEnrollment()**](AgentsApi.md#pollAgentEnrollment) | **POST** /orgs/{orgId}/api/v1/agents/enrollments/token | Poll an agent enrollment (no credential) |
| [**registerAgent()**](AgentsApi.md#registerAgent) | **POST** /orgs/{orgId}/api/v1/agents/register | Register (or re-register) an agent |
| [**reportAgentUsage()**](AgentsApi.md#reportAgentUsage) | **POST** /orgs/{orgId}/api/v1/agents/me/usage | Report the model tokens and cost that the agent used |
| [**startAgentEnrollment()**](AgentsApi.md#startAgentEnrollment) | **POST** /orgs/{orgId}/api/v1/agents/enrollments | Start an agent enrollment (no credential) |
| [**verifyAgentCard()**](AgentsApi.md#verifyAgentCard) | **POST** /orgs/{orgId}/api/v1/agents/agent-card/verify | Verify a signed A2A agent card |


## `actionRecordKeys()`

```php
actionRecordKeys($orgId): \LumoAuth\ApiClient\Model\ActionRecordKeysResponse
```

Public keys of the signed action records

Every key that signed an action record of the organization, as a JWK Set. A rotated, revoked or removed key stays listed, so that older records keep verifying; `lumo_key_status` gives its state. Public and cacheable (Cache-Control: public, max-age=3600). Do not use this document to verify tokens.

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');



$apiInstance = new LumoAuth\ApiClient\Api\AgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client()
);
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->actionRecordKeys($orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AgentsApi->actionRecordKeys: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\ActionRecordKeysResponse**](../Model/ActionRecordKeysResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `agentApprovalRedeem()`

```php
agentApprovalRedeem($orgId, $token, $agentApprovalRedeemRequest): \LumoAuth\ApiClient\Model\AgentApprovalRedeemResponse
```

Spend one use of an approved action, for one exact call.

The agent's enforcement code calls this BEFORE it runs the approved call, and runs the call only when the answer is 200 with `redeemed: true`. An approval says yes once (or `max_uses` times), within ten minutes of the decision.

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


$apiInstance = new LumoAuth\ApiClient\Api\AgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$token = 'token_example'; // string
$agentApprovalRedeemRequest = new \LumoAuth\ApiClient\Model\AgentApprovalRedeemRequest(); // \LumoAuth\ApiClient\Model\AgentApprovalRedeemRequest

try {
    $result = $apiInstance->agentApprovalRedeem($orgId, $token, $agentApprovalRedeemRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AgentsApi->agentApprovalRedeem: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **token** | **string**|  | |
| **agentApprovalRedeemRequest** | [**\LumoAuth\ApiClient\Model\AgentApprovalRedeemRequest**](../Model/AgentApprovalRedeemRequest.md)|  | [optional] |

### Return type

[**\LumoAuth\ApiClient\Model\AgentApprovalRedeemResponse**](../Model/AgentApprovalRedeemResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `agentsMeToolCalls()`

```php
agentsMeToolCalls($orgId, $agentsMeToolCallsRequest): \LumoAuth\ApiClient\Model\AgentsMeToolCallsResponse
```

Report the tool calls that the agent's host gated

Records each call as an agent.tool_call.reported audit entry and as one signed action record of kind report, both marked as reported by the agent. Send what the host knows after a call: the tool, how the gate decided (allowed or denied by LumoAuth, approved, refused or expired by a person, blocked by the host's own rules) and the outcome. Never send arguments or results: arguments_sha256 identifies the arguments, and an unknown field is refused. Up to 50 calls per report. Agent credentials only; portal test tokens and scope-narrowed tokens are refused. Rate limited per agent.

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


$apiInstance = new LumoAuth\ApiClient\Api\AgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentsMeToolCallsRequest = new \LumoAuth\ApiClient\Model\AgentsMeToolCallsRequest(); // \LumoAuth\ApiClient\Model\AgentsMeToolCallsRequest

try {
    $result = $apiInstance->agentsMeToolCalls($orgId, $agentsMeToolCallsRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AgentsApi->agentsMeToolCalls: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentsMeToolCallsRequest** | [**\LumoAuth\ApiClient\Model\AgentsMeToolCallsRequest**](../Model/AgentsMeToolCallsRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AgentsMeToolCallsResponse**](../Model/AgentsMeToolCallsResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `ask()`

```php
ask($orgId, $askRequest): \LumoAuth\ApiClient\Model\AskResponse
```

Agent-friendly permission check (Natural Language style)

POST /orgs/{orgId}/api/v1/agents/ask Body: {   \"action\": \"document:read\",   \"context\": {\"id\": \"123\"} }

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


$apiInstance = new LumoAuth\ApiClient\Api\AgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$askRequest = new \LumoAuth\ApiClient\Model\AskRequest(); // \LumoAuth\ApiClient\Model\AskRequest

try {
    $result = $apiInstance->ask($orgId, $askRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AgentsApi->ask: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **askRequest** | [**\LumoAuth\ApiClient\Model\AskRequest**](../Model/AskRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AskResponse**](../Model/AskResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `attest()`

```php
attest($orgId, $agentId, $attestRequest): \LumoAuth\ApiClient\Model\AttestResponse
```

Workload attestation: exchange a cloud OIDC token for an agent access token

Public (the attestation token is the credential). The agent runtime presents a cloud-issued OIDC token (GitHub Actions, GCP, AWS IRSA, Kubernetes, Azure, SPIFFE, …); its signature is verified against the issuer JWKS and its subject against the agent's registered workload identity binding. Rate limited per IP and per agent; every rejection is the same generic 401.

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


$apiInstance = new LumoAuth\ApiClient\Api\AgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string
$attestRequest = new \LumoAuth\ApiClient\Model\AttestRequest(); // \LumoAuth\ApiClient\Model\AttestRequest

try {
    $result = $apiInstance->attest($orgId, $agentId, $attestRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AgentsApi->attest: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**|  | |
| **attestRequest** | [**\LumoAuth\ApiClient\Model\AttestRequest**](../Model/AttestRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AttestResponse**](../Model/AttestResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `authorizeMcp()`

```php
authorizeMcp($orgId, $authorizeMcpRequest): \LumoAuth\ApiClient\Model\AuthorizeMcpResponse
```

Per-MCP-tool authorization for the authenticated agent (dx B3).

An AGENT asks about itself: \"may I invoke <server>/<tool>?\" — with its own credential, before it calls the tool. Zanzibar-backed allow/deny (tool-level or server-wide grant), audited either way.  An MCP SERVER must not use this endpoint: it would have to forward the agent's token (MCP 2026-07-28 forbids token passthrough). Servers call POST /orgs/{orgId}/api/v1/mcp/servers/{serverId}/tools/authorize with their own client-credentials token instead ({@see \\McpAuthorizationController::authorizeTool()}).  POST /orgs/{orgId}/api/v1/agents/me/mcp/authorize Body: { \"server_id\": \"mcp_0123…\", \"tool\": \"send_payment_reminder\" }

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


$apiInstance = new LumoAuth\ApiClient\Api\AgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$authorizeMcpRequest = new \LumoAuth\ApiClient\Model\AuthorizeMcpRequest(); // \LumoAuth\ApiClient\Model\AuthorizeMcpRequest

try {
    $result = $apiInstance->authorizeMcp($orgId, $authorizeMcpRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AgentsApi->authorizeMcp: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **authorizeMcpRequest** | [**\LumoAuth\ApiClient\Model\AuthorizeMcpRequest**](../Model/AuthorizeMcpRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AuthorizeMcpResponse**](../Model/AuthorizeMcpResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `createApproval()`

```php
createApproval($orgId, $createApprovalRequest): \LumoAuth\ApiClient\Model\CreateApprovalResponse
```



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


$apiInstance = new LumoAuth\ApiClient\Api\AgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$createApprovalRequest = new \LumoAuth\ApiClient\Model\CreateApprovalRequest(); // \LumoAuth\ApiClient\Model\CreateApprovalRequest

try {
    $result = $apiInstance->createApproval($orgId, $createApprovalRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AgentsApi->createApproval: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **createApprovalRequest** | [**\LumoAuth\ApiClient\Model\CreateApprovalRequest**](../Model/CreateApprovalRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\CreateApprovalResponse**](../Model/CreateApprovalResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `getAgentCard()`

```php
getAgentCard($orgId, $agentId): \LumoAuth\ApiClient\Model\SignedAgentCard
```

Signed A2A agent card

Public. Returns the JWS-signed A2A AgentCard of an active agent that has published an A2A endpoint. Cacheable (Cache-Control: public, max-age=300).

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');



$apiInstance = new LumoAuth\ApiClient\Api\AgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client()
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string

try {
    $result = $apiInstance->getAgentCard($orgId, $agentId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AgentsApi->getAgentCard: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\SignedAgentCard**](../Model/SignedAgentCard.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `getApprovalStatus()`

```php
getApprovalStatus($orgId, $token): \LumoAuth\ApiClient\Model\GetApprovalStatusResponse
```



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


$apiInstance = new LumoAuth\ApiClient\Api\AgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$token = 'token_example'; // string

try {
    $result = $apiInstance->getApprovalStatus($orgId, $token);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AgentsApi->getApprovalStatus: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **token** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\GetApprovalStatusResponse**](../Model/GetApprovalStatusResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `getCurrentAgent()`

```php
getCurrentAgent($orgId): \LumoAuth\ApiClient\Model\GetCurrentAgentResponse
```

Get details about the currently authenticated agent

GET /orgs/{orgId}/api/v1/agents/me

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


$apiInstance = new LumoAuth\ApiClient\Api\AgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->getCurrentAgent($orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AgentsApi->getCurrentAgent: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\GetCurrentAgentResponse**](../Model/GetCurrentAgentResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `pollAgentEnrollment()`

```php
pollAgentEnrollment($orgId, $pollAgentEnrollmentRequest): \LumoAuth\ApiClient\Model\PollAgentEnrollmentResponse
```

Poll an agent enrollment (no credential)

Polled by the setup command with its enrollment code, no faster than the interval (RFC 8628 §3.4 style). While nobody has decided: 400 authorization_pending; polled too fast: 400 slow_down (and the interval grows by 5 seconds); refused: 400 access_denied; after expiry, for an unknown code, or once the result was delivered: 400 expired_token. Approved: 200 with the agent id, once. The enrollment code is not a credential of the agent: the result names the agent, the private key that authenticates it never leaves the machine.

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');



$apiInstance = new LumoAuth\ApiClient\Api\AgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client()
);
$orgId = 'orgId_example'; // string
$pollAgentEnrollmentRequest = new \LumoAuth\ApiClient\Model\PollAgentEnrollmentRequest(); // \LumoAuth\ApiClient\Model\PollAgentEnrollmentRequest

try {
    $result = $apiInstance->pollAgentEnrollment($orgId, $pollAgentEnrollmentRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AgentsApi->pollAgentEnrollment: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **pollAgentEnrollmentRequest** | [**\LumoAuth\ApiClient\Model\PollAgentEnrollmentRequest**](../Model/PollAgentEnrollmentRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\PollAgentEnrollmentResponse**](../Model/PollAgentEnrollmentResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `registerAgent()`

```php
registerAgent($orgId, $registerAgentRequest): \LumoAuth\ApiClient\Model\RegisterAgentResponse
```

Register (or re-register) an agent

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


$apiInstance = new LumoAuth\ApiClient\Api\AgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$registerAgentRequest = new \LumoAuth\ApiClient\Model\RegisterAgentRequest(); // \LumoAuth\ApiClient\Model\RegisterAgentRequest

try {
    $result = $apiInstance->registerAgent($orgId, $registerAgentRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AgentsApi->registerAgent: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **registerAgentRequest** | [**\LumoAuth\ApiClient\Model\RegisterAgentRequest**](../Model/RegisterAgentRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\RegisterAgentResponse**](../Model/RegisterAgentResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `reportAgentUsage()`

```php
reportAgentUsage($orgId, $adminAgentsReportUsageRequest): \LumoAuth\ApiClient\Model\ReportAgentUsageResponse
```

Report the model tokens and cost that the agent used

Adds the reported tokens and cost to the agent's budget windows (current UTC hour, day and month). LumoAuth does not see model calls, so token and cost limits apply only to usage that is reported here or through the Admin API. The report adds no API call and is accepted even when the budget is spent. Agent credentials only; portal test tokens are refused. Rate limited per agent.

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


$apiInstance = new LumoAuth\ApiClient\Api\AgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$adminAgentsReportUsageRequest = new \LumoAuth\ApiClient\Model\AdminAgentsReportUsageRequest(); // \LumoAuth\ApiClient\Model\AdminAgentsReportUsageRequest

try {
    $result = $apiInstance->reportAgentUsage($orgId, $adminAgentsReportUsageRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AgentsApi->reportAgentUsage: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **adminAgentsReportUsageRequest** | [**\LumoAuth\ApiClient\Model\AdminAgentsReportUsageRequest**](../Model/AdminAgentsReportUsageRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\ReportAgentUsageResponse**](../Model/ReportAgentUsageResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `startAgentEnrollment()`

```php
startAgentEnrollment($orgId, $startAgentEnrollmentRequest): \LumoAuth\ApiClient\Model\StartAgentEnrollmentResponse
```

Start an agent enrollment (no credential)

The setup command of a personal agent sends its public key and the capabilities it asks for, and gets a user code to show its owner. A signed-in person with permission to create agents opens verification_uri, types the code, checks the key fingerprint against the one in the terminal, adjusts the checklist and approves; the machine then polls the token endpoint of the enrollment for the agent id. No credential is sent or needed. Text is cleaned like any untrusted text; exactly one public key is accepted. The risk, label and checked members of a capability are the machine's own description: the approval page shows the scope itself, grades it from the scope, and pre-ticks only capabilities that it reads as plain reads. Rate limited per client address and per organization. An organization holds at most 20 waiting requests and one client address at most 3; when a queue is full, a new request replaces a waiting one that nobody has opened on the approval page, and that one then answers expired_token.

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');



$apiInstance = new LumoAuth\ApiClient\Api\AgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client()
);
$orgId = 'orgId_example'; // string
$startAgentEnrollmentRequest = new \LumoAuth\ApiClient\Model\StartAgentEnrollmentRequest(); // \LumoAuth\ApiClient\Model\StartAgentEnrollmentRequest

try {
    $result = $apiInstance->startAgentEnrollment($orgId, $startAgentEnrollmentRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AgentsApi->startAgentEnrollment: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **startAgentEnrollmentRequest** | [**\LumoAuth\ApiClient\Model\StartAgentEnrollmentRequest**](../Model/StartAgentEnrollmentRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\StartAgentEnrollmentResponse**](../Model/StartAgentEnrollmentResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `verifyAgentCard()`

```php
verifyAgentCard($orgId, $requestBody): \LumoAuth\ApiClient\Model\VerifyAgentCardResponse
```

Verify a signed A2A agent card

Authenticated (user, agent or API key of this organization). The body is the signed card itself, or {\"card\": {...}, \"jwks_uri\": \"https://...\"} to verify against an external issuer's key set (SSRF-guarded); by default the organization's own JWKS is used.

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


$apiInstance = new LumoAuth\ApiClient\Api\AgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$requestBody = NULL; // array<string,mixed>

try {
    $result = $apiInstance->verifyAgentCard($orgId, $requestBody);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AgentsApi->verifyAgentCard: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **requestBody** | [**array<string,mixed>**](../Model/mixed.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\VerifyAgentCardResponse**](../Model/VerifyAgentCardResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)
