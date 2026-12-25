# LumoAuthApiClient::AgentsApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
| ------ | ------------ | ----------- |
| [**action_record_keys**](AgentsApi.md#action_record_keys) | **GET** /orgs/{orgId}/api/v1/.well-known/action-record-keys.json | Public keys of the signed action records |
| [**agent_approval_redeem**](AgentsApi.md#agent_approval_redeem) | **POST** /orgs/{orgId}/api/v1/agents/me/approvals/{token}/redeem | Spend one use of an approved action, for one exact call. |
| [**agents_me_tool_calls**](AgentsApi.md#agents_me_tool_calls) | **POST** /orgs/{orgId}/api/v1/agents/me/tool-calls | Report the tool calls that the agent&#39;s host gated |
| [**ask**](AgentsApi.md#ask) | **POST** /orgs/{orgId}/api/v1/agents/ask | Agent-friendly permission check (Natural Language style) |
| [**attest**](AgentsApi.md#attest) | **POST** /orgs/{orgId}/api/v1/agents/{agentId}/attest | Workload attestation: exchange a cloud OIDC token for an agent access token |
| [**authorize_mcp**](AgentsApi.md#authorize_mcp) | **POST** /orgs/{orgId}/api/v1/agents/me/mcp/authorize | Per-MCP-tool authorization for the authenticated agent (dx B3). |
| [**create_approval**](AgentsApi.md#create_approval) | **POST** /orgs/{orgId}/api/v1/agents/me/approvals |  |
| [**get_agent_card**](AgentsApi.md#get_agent_card) | **GET** /orgs/{orgId}/api/v1/agents/{agentId}/agent-card | Signed A2A agent card |
| [**get_approval_status**](AgentsApi.md#get_approval_status) | **GET** /orgs/{orgId}/api/v1/agents/me/approvals/{token}/status |  |
| [**get_current_agent**](AgentsApi.md#get_current_agent) | **GET** /orgs/{orgId}/api/v1/agents/me | Get details about the currently authenticated agent |
| [**poll_agent_enrollment**](AgentsApi.md#poll_agent_enrollment) | **POST** /orgs/{orgId}/api/v1/agents/enrollments/token | Poll an agent enrollment (no credential) |
| [**register_agent**](AgentsApi.md#register_agent) | **POST** /orgs/{orgId}/api/v1/agents/register | Register (or re-register) an agent |
| [**report_agent_usage**](AgentsApi.md#report_agent_usage) | **POST** /orgs/{orgId}/api/v1/agents/me/usage | Report the model tokens and cost that the agent used |
| [**start_agent_enrollment**](AgentsApi.md#start_agent_enrollment) | **POST** /orgs/{orgId}/api/v1/agents/enrollments | Start an agent enrollment (no credential) |
| [**verify_agent_card**](AgentsApi.md#verify_agent_card) | **POST** /orgs/{orgId}/api/v1/agents/agent-card/verify | Verify a signed A2A agent card |


## action_record_keys

> <ActionRecordKeysResponse> action_record_keys(org_id)

Public keys of the signed action records

Every key that signed an action record of the organization, as a JWK Set. A rotated, revoked or removed key stays listed, so that older records keep verifying; `lumo_key_status` gives its state. Public and cacheable (Cache-Control: public, max-age=3600). Do not use this document to verify tokens.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::AgentsApi.new
org_id = 'org_id_example' # String | 

begin
  # Public keys of the signed action records
  result = api_instance.action_record_keys(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->action_record_keys: #{e}"
end
```

#### Using the action_record_keys_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<ActionRecordKeysResponse>, Integer, Hash)> action_record_keys_with_http_info(org_id)

```ruby
begin
  # Public keys of the signed action records
  data, status_code, headers = api_instance.action_record_keys_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <ActionRecordKeysResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->action_record_keys_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

[**ActionRecordKeysResponse**](ActionRecordKeysResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## agent_approval_redeem

> <AgentApprovalRedeemResponse> agent_approval_redeem(org_id, token, opts)

Spend one use of an approved action, for one exact call.

The agent's enforcement code calls this BEFORE it runs the approved call, and runs the call only when the answer is 200 with `redeemed: true`. An approval says yes once (or `max_uses` times), within ten minutes of the decision.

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

api_instance = LumoAuthApiClient::AgentsApi.new
org_id = 'org_id_example' # String | 
token = 'token_example' # String | 
opts = {
  agent_approval_redeem_request: LumoAuthApiClient::AgentApprovalRedeemRequest.new # AgentApprovalRedeemRequest | 
}

begin
  # Spend one use of an approved action, for one exact call.
  result = api_instance.agent_approval_redeem(org_id, token, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->agent_approval_redeem: #{e}"
end
```

#### Using the agent_approval_redeem_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AgentApprovalRedeemResponse>, Integer, Hash)> agent_approval_redeem_with_http_info(org_id, token, opts)

```ruby
begin
  # Spend one use of an approved action, for one exact call.
  data, status_code, headers = api_instance.agent_approval_redeem_with_http_info(org_id, token, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AgentApprovalRedeemResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->agent_approval_redeem_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **token** | **String** |  |  |
| **agent_approval_redeem_request** | [**AgentApprovalRedeemRequest**](AgentApprovalRedeemRequest.md) |  | [optional] |

### Return type

[**AgentApprovalRedeemResponse**](AgentApprovalRedeemResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## agents_me_tool_calls

> <AgentsMeToolCallsResponse> agents_me_tool_calls(org_id, agents_me_tool_calls_request)

Report the tool calls that the agent's host gated

Records each call as an agent.tool_call.reported audit entry and as one signed action record of kind report, both marked as reported by the agent. Send what the host knows after a call: the tool, how the gate decided (allowed or denied by LumoAuth, approved, refused or expired by a person, blocked by the host's own rules) and the outcome. Never send arguments or results: arguments_sha256 identifies the arguments, and an unknown field is refused. Up to 50 calls per report. Agent credentials only; portal test tokens and scope-narrowed tokens are refused. Rate limited per agent.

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

api_instance = LumoAuthApiClient::AgentsApi.new
org_id = 'org_id_example' # String | 
agents_me_tool_calls_request = LumoAuthApiClient::AgentsMeToolCallsRequest.new # AgentsMeToolCallsRequest | 

begin
  # Report the tool calls that the agent's host gated
  result = api_instance.agents_me_tool_calls(org_id, agents_me_tool_calls_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->agents_me_tool_calls: #{e}"
end
```

#### Using the agents_me_tool_calls_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AgentsMeToolCallsResponse>, Integer, Hash)> agents_me_tool_calls_with_http_info(org_id, agents_me_tool_calls_request)

```ruby
begin
  # Report the tool calls that the agent's host gated
  data, status_code, headers = api_instance.agents_me_tool_calls_with_http_info(org_id, agents_me_tool_calls_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AgentsMeToolCallsResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->agents_me_tool_calls_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **agents_me_tool_calls_request** | [**AgentsMeToolCallsRequest**](AgentsMeToolCallsRequest.md) |  |  |

### Return type

[**AgentsMeToolCallsResponse**](AgentsMeToolCallsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## ask

> <AskResponse> ask(org_id, ask_request)

Agent-friendly permission check (Natural Language style)

POST /orgs/{orgId}/api/v1/agents/ask Body: {   \"action\": \"document:read\",   \"context\": {\"id\": \"123\"} }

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

api_instance = LumoAuthApiClient::AgentsApi.new
org_id = 'org_id_example' # String | 
ask_request = LumoAuthApiClient::AskRequest.new # AskRequest | 

begin
  # Agent-friendly permission check (Natural Language style)
  result = api_instance.ask(org_id, ask_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->ask: #{e}"
end
```

#### Using the ask_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AskResponse>, Integer, Hash)> ask_with_http_info(org_id, ask_request)

```ruby
begin
  # Agent-friendly permission check (Natural Language style)
  data, status_code, headers = api_instance.ask_with_http_info(org_id, ask_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AskResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->ask_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **ask_request** | [**AskRequest**](AskRequest.md) |  |  |

### Return type

[**AskResponse**](AskResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## attest

> <AttestResponse> attest(org_id, agent_id, attest_request)

Workload attestation: exchange a cloud OIDC token for an agent access token

Public (the attestation token is the credential). The agent runtime presents a cloud-issued OIDC token (GitHub Actions, GCP, AWS IRSA, Kubernetes, Azure, SPIFFE, …); its signature is verified against the issuer JWKS and its subject against the agent's registered workload identity binding. Rate limited per IP and per agent; every rejection is the same generic 401.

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

api_instance = LumoAuthApiClient::AgentsApi.new
org_id = 'org_id_example' # String | 
agent_id = 'agent_id_example' # String | 
attest_request = LumoAuthApiClient::AttestRequest.new({attestation_token: 'attestation_token_example'}) # AttestRequest | 

begin
  # Workload attestation: exchange a cloud OIDC token for an agent access token
  result = api_instance.attest(org_id, agent_id, attest_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->attest: #{e}"
end
```

#### Using the attest_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AttestResponse>, Integer, Hash)> attest_with_http_info(org_id, agent_id, attest_request)

```ruby
begin
  # Workload attestation: exchange a cloud OIDC token for an agent access token
  data, status_code, headers = api_instance.attest_with_http_info(org_id, agent_id, attest_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AttestResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->attest_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **agent_id** | **String** |  |  |
| **attest_request** | [**AttestRequest**](AttestRequest.md) |  |  |

### Return type

[**AttestResponse**](AttestResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## authorize_mcp

> <AuthorizeMcpResponse> authorize_mcp(org_id, authorize_mcp_request)

Per-MCP-tool authorization for the authenticated agent (dx B3).

An AGENT asks about itself: \"may I invoke <server>/<tool>?\" — with its own credential, before it calls the tool. Zanzibar-backed allow/deny (tool-level or server-wide grant), audited either way.  An MCP SERVER must not use this endpoint: it would have to forward the agent's token (MCP 2026-07-28 forbids token passthrough). Servers call POST /orgs/{orgId}/api/v1/mcp/servers/{serverId}/tools/authorize with their own client-credentials token instead ({@see \\McpAuthorizationController::authorizeTool()}).  POST /orgs/{orgId}/api/v1/agents/me/mcp/authorize Body: { \"server_id\": \"mcp_0123…\", \"tool\": \"send_payment_reminder\" }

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

api_instance = LumoAuthApiClient::AgentsApi.new
org_id = 'org_id_example' # String | 
authorize_mcp_request = LumoAuthApiClient::AuthorizeMcpRequest.new # AuthorizeMcpRequest | 

begin
  # Per-MCP-tool authorization for the authenticated agent (dx B3).
  result = api_instance.authorize_mcp(org_id, authorize_mcp_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->authorize_mcp: #{e}"
end
```

#### Using the authorize_mcp_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AuthorizeMcpResponse>, Integer, Hash)> authorize_mcp_with_http_info(org_id, authorize_mcp_request)

```ruby
begin
  # Per-MCP-tool authorization for the authenticated agent (dx B3).
  data, status_code, headers = api_instance.authorize_mcp_with_http_info(org_id, authorize_mcp_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AuthorizeMcpResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->authorize_mcp_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **authorize_mcp_request** | [**AuthorizeMcpRequest**](AuthorizeMcpRequest.md) |  |  |

### Return type

[**AuthorizeMcpResponse**](AuthorizeMcpResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## create_approval

> <CreateApprovalResponse> create_approval(org_id, create_approval_request)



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

api_instance = LumoAuthApiClient::AgentsApi.new
org_id = 'org_id_example' # String | 
create_approval_request = LumoAuthApiClient::CreateApprovalRequest.new # CreateApprovalRequest | 

begin
  
  result = api_instance.create_approval(org_id, create_approval_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->create_approval: #{e}"
end
```

#### Using the create_approval_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<CreateApprovalResponse>, Integer, Hash)> create_approval_with_http_info(org_id, create_approval_request)

```ruby
begin
  
  data, status_code, headers = api_instance.create_approval_with_http_info(org_id, create_approval_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <CreateApprovalResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->create_approval_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **create_approval_request** | [**CreateApprovalRequest**](CreateApprovalRequest.md) |  |  |

### Return type

[**CreateApprovalResponse**](CreateApprovalResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## get_agent_card

> <SignedAgentCard> get_agent_card(org_id, agent_id)

Signed A2A agent card

Public. Returns the JWS-signed A2A AgentCard of an active agent that has published an A2A endpoint. Cacheable (Cache-Control: public, max-age=300).

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::AgentsApi.new
org_id = 'org_id_example' # String | 
agent_id = 'agent_id_example' # String | 

begin
  # Signed A2A agent card
  result = api_instance.get_agent_card(org_id, agent_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->get_agent_card: #{e}"
end
```

#### Using the get_agent_card_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<SignedAgentCard>, Integer, Hash)> get_agent_card_with_http_info(org_id, agent_id)

```ruby
begin
  # Signed A2A agent card
  data, status_code, headers = api_instance.get_agent_card_with_http_info(org_id, agent_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <SignedAgentCard>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->get_agent_card_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **agent_id** | **String** |  |  |

### Return type

[**SignedAgentCard**](SignedAgentCard.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## get_approval_status

> <GetApprovalStatusResponse> get_approval_status(org_id, token)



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

api_instance = LumoAuthApiClient::AgentsApi.new
org_id = 'org_id_example' # String | 
token = 'token_example' # String | 

begin
  
  result = api_instance.get_approval_status(org_id, token)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->get_approval_status: #{e}"
end
```

#### Using the get_approval_status_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<GetApprovalStatusResponse>, Integer, Hash)> get_approval_status_with_http_info(org_id, token)

```ruby
begin
  
  data, status_code, headers = api_instance.get_approval_status_with_http_info(org_id, token)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <GetApprovalStatusResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->get_approval_status_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **token** | **String** |  |  |

### Return type

[**GetApprovalStatusResponse**](GetApprovalStatusResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## get_current_agent

> <GetCurrentAgentResponse> get_current_agent(org_id)

Get details about the currently authenticated agent

GET /orgs/{orgId}/api/v1/agents/me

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

api_instance = LumoAuthApiClient::AgentsApi.new
org_id = 'org_id_example' # String | 

begin
  # Get details about the currently authenticated agent
  result = api_instance.get_current_agent(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->get_current_agent: #{e}"
end
```

#### Using the get_current_agent_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<GetCurrentAgentResponse>, Integer, Hash)> get_current_agent_with_http_info(org_id)

```ruby
begin
  # Get details about the currently authenticated agent
  data, status_code, headers = api_instance.get_current_agent_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <GetCurrentAgentResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->get_current_agent_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

[**GetCurrentAgentResponse**](GetCurrentAgentResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## poll_agent_enrollment

> <PollAgentEnrollmentResponse> poll_agent_enrollment(org_id, poll_agent_enrollment_request)

Poll an agent enrollment (no credential)

Polled by the setup command with its enrollment code, no faster than the interval (RFC 8628 §3.4 style). While nobody has decided: 400 authorization_pending; polled too fast: 400 slow_down (and the interval grows by 5 seconds); refused: 400 access_denied; after expiry, for an unknown code, or once the result was delivered: 400 expired_token. Approved: 200 with the agent id, once. The enrollment code is not a credential of the agent: the result names the agent, the private key that authenticates it never leaves the machine.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::AgentsApi.new
org_id = 'org_id_example' # String | 
poll_agent_enrollment_request = LumoAuthApiClient::PollAgentEnrollmentRequest.new({enrollment_code: 'enrollment_code_example'}) # PollAgentEnrollmentRequest | 

begin
  # Poll an agent enrollment (no credential)
  result = api_instance.poll_agent_enrollment(org_id, poll_agent_enrollment_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->poll_agent_enrollment: #{e}"
end
```

#### Using the poll_agent_enrollment_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<PollAgentEnrollmentResponse>, Integer, Hash)> poll_agent_enrollment_with_http_info(org_id, poll_agent_enrollment_request)

```ruby
begin
  # Poll an agent enrollment (no credential)
  data, status_code, headers = api_instance.poll_agent_enrollment_with_http_info(org_id, poll_agent_enrollment_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <PollAgentEnrollmentResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->poll_agent_enrollment_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **poll_agent_enrollment_request** | [**PollAgentEnrollmentRequest**](PollAgentEnrollmentRequest.md) |  |  |

### Return type

[**PollAgentEnrollmentResponse**](PollAgentEnrollmentResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## register_agent

> <RegisterAgentResponse> register_agent(org_id, register_agent_request)

Register (or re-register) an agent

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

api_instance = LumoAuthApiClient::AgentsApi.new
org_id = 'org_id_example' # String | 
register_agent_request = LumoAuthApiClient::RegisterAgentRequest.new # RegisterAgentRequest | 

begin
  # Register (or re-register) an agent
  result = api_instance.register_agent(org_id, register_agent_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->register_agent: #{e}"
end
```

#### Using the register_agent_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<RegisterAgentResponse>, Integer, Hash)> register_agent_with_http_info(org_id, register_agent_request)

```ruby
begin
  # Register (or re-register) an agent
  data, status_code, headers = api_instance.register_agent_with_http_info(org_id, register_agent_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <RegisterAgentResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->register_agent_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **register_agent_request** | [**RegisterAgentRequest**](RegisterAgentRequest.md) |  |  |

### Return type

[**RegisterAgentResponse**](RegisterAgentResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## report_agent_usage

> <ReportAgentUsageResponse> report_agent_usage(org_id, admin_agents_report_usage_request)

Report the model tokens and cost that the agent used

Adds the reported tokens and cost to the agent's budget windows (current UTC hour, day and month). LumoAuth does not see model calls, so token and cost limits apply only to usage that is reported here or through the Admin API. The report adds no API call and is accepted even when the budget is spent. Agent credentials only; portal test tokens are refused. Rate limited per agent.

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

api_instance = LumoAuthApiClient::AgentsApi.new
org_id = 'org_id_example' # String | 
admin_agents_report_usage_request = LumoAuthApiClient::AdminAgentsReportUsageRequest.new # AdminAgentsReportUsageRequest | 

begin
  # Report the model tokens and cost that the agent used
  result = api_instance.report_agent_usage(org_id, admin_agents_report_usage_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->report_agent_usage: #{e}"
end
```

#### Using the report_agent_usage_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<ReportAgentUsageResponse>, Integer, Hash)> report_agent_usage_with_http_info(org_id, admin_agents_report_usage_request)

```ruby
begin
  # Report the model tokens and cost that the agent used
  data, status_code, headers = api_instance.report_agent_usage_with_http_info(org_id, admin_agents_report_usage_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <ReportAgentUsageResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->report_agent_usage_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **admin_agents_report_usage_request** | [**AdminAgentsReportUsageRequest**](AdminAgentsReportUsageRequest.md) |  |  |

### Return type

[**ReportAgentUsageResponse**](ReportAgentUsageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## start_agent_enrollment

> <StartAgentEnrollmentResponse> start_agent_enrollment(org_id, start_agent_enrollment_request)

Start an agent enrollment (no credential)

The setup command of a personal agent sends its public key and the capabilities it asks for, and gets a user code to show its owner. A signed-in person with permission to create agents opens verification_uri, types the code, checks the key fingerprint against the one in the terminal, adjusts the checklist and approves; the machine then polls the token endpoint of the enrollment for the agent id. No credential is sent or needed. Text is cleaned like any untrusted text; exactly one public key is accepted. The risk, label and checked members of a capability are the machine's own description: the approval page shows the scope itself, grades it from the scope, and pre-ticks only capabilities that it reads as plain reads. Rate limited per client address and per organization. An organization holds at most 20 waiting requests and one client address at most 3; when a queue is full, a new request replaces a waiting one that nobody has opened on the approval page, and that one then answers expired_token.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::AgentsApi.new
org_id = 'org_id_example' # String | 
start_agent_enrollment_request = LumoAuthApiClient::StartAgentEnrollmentRequest.new({name: 'OpenClaw on mac-mini', host: 'openclaw', jwks: LumoAuthApiClient::StartAgentEnrollmentRequestJwks.new, capabilities: [LumoAuthApiClient::StartAgentEnrollmentRequestCapabilitiesItem.new({scope: 'files:read', risk: 'read'})]}) # StartAgentEnrollmentRequest | 

begin
  # Start an agent enrollment (no credential)
  result = api_instance.start_agent_enrollment(org_id, start_agent_enrollment_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->start_agent_enrollment: #{e}"
end
```

#### Using the start_agent_enrollment_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<StartAgentEnrollmentResponse>, Integer, Hash)> start_agent_enrollment_with_http_info(org_id, start_agent_enrollment_request)

```ruby
begin
  # Start an agent enrollment (no credential)
  data, status_code, headers = api_instance.start_agent_enrollment_with_http_info(org_id, start_agent_enrollment_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <StartAgentEnrollmentResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->start_agent_enrollment_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **start_agent_enrollment_request** | [**StartAgentEnrollmentRequest**](StartAgentEnrollmentRequest.md) |  |  |

### Return type

[**StartAgentEnrollmentResponse**](StartAgentEnrollmentResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## verify_agent_card

> <VerifyAgentCardResponse> verify_agent_card(org_id, request_body)

Verify a signed A2A agent card

Authenticated (user, agent or API key of this organization). The body is the signed card itself, or {\"card\": {...}, \"jwks_uri\": \"https://...\"} to verify against an external issuer's key set (SSRF-guarded); by default the organization's own JWKS is used.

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

api_instance = LumoAuthApiClient::AgentsApi.new
org_id = 'org_id_example' # String | 
request_body = { key: 3.56} # Hash<String, Object> | 

begin
  # Verify a signed A2A agent card
  result = api_instance.verify_agent_card(org_id, request_body)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->verify_agent_card: #{e}"
end
```

#### Using the verify_agent_card_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<VerifyAgentCardResponse>, Integer, Hash)> verify_agent_card_with_http_info(org_id, request_body)

```ruby
begin
  # Verify a signed A2A agent card
  data, status_code, headers = api_instance.verify_agent_card_with_http_info(org_id, request_body)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <VerifyAgentCardResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AgentsApi->verify_agent_card_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **request_body** | [**Hash&lt;String, Object&gt;**](Object.md) |  |  |

### Return type

[**VerifyAgentCardResponse**](VerifyAgentCardResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

