# lumoauth_api_client.AgentsApi

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**action_record_keys**](AgentsApi.md#action_record_keys) | **GET** /orgs/{orgId}/api/v1/.well-known/action-record-keys.json | Public keys of the signed action records
[**agent_approval_redeem**](AgentsApi.md#agent_approval_redeem) | **POST** /orgs/{orgId}/api/v1/agents/me/approvals/{token}/redeem | Spend one use of an approved action, for one exact call.
[**agents_me_tool_calls**](AgentsApi.md#agents_me_tool_calls) | **POST** /orgs/{orgId}/api/v1/agents/me/tool-calls | Report the tool calls that the agent&#39;s host gated
[**ask**](AgentsApi.md#ask) | **POST** /orgs/{orgId}/api/v1/agents/ask | Agent-friendly permission check (Natural Language style)
[**attest**](AgentsApi.md#attest) | **POST** /orgs/{orgId}/api/v1/agents/{agentId}/attest | Workload attestation: exchange a cloud OIDC token for an agent access token
[**authorize_mcp**](AgentsApi.md#authorize_mcp) | **POST** /orgs/{orgId}/api/v1/agents/me/mcp/authorize | Per-MCP-tool authorization for the authenticated agent (dx B3).
[**create_approval**](AgentsApi.md#create_approval) | **POST** /orgs/{orgId}/api/v1/agents/me/approvals | 
[**get_agent_card**](AgentsApi.md#get_agent_card) | **GET** /orgs/{orgId}/api/v1/agents/{agentId}/agent-card | Signed A2A agent card
[**get_approval_status**](AgentsApi.md#get_approval_status) | **GET** /orgs/{orgId}/api/v1/agents/me/approvals/{token}/status | 
[**get_current_agent**](AgentsApi.md#get_current_agent) | **GET** /orgs/{orgId}/api/v1/agents/me | Get details about the currently authenticated agent
[**poll_agent_enrollment**](AgentsApi.md#poll_agent_enrollment) | **POST** /orgs/{orgId}/api/v1/agents/enrollments/token | Poll an agent enrollment (no credential)
[**register_agent**](AgentsApi.md#register_agent) | **POST** /orgs/{orgId}/api/v1/agents/register | Register (or re-register) an agent
[**report_agent_usage**](AgentsApi.md#report_agent_usage) | **POST** /orgs/{orgId}/api/v1/agents/me/usage | Report the model tokens and cost that the agent used
[**start_agent_enrollment**](AgentsApi.md#start_agent_enrollment) | **POST** /orgs/{orgId}/api/v1/agents/enrollments | Start an agent enrollment (no credential)
[**verify_agent_card**](AgentsApi.md#verify_agent_card) | **POST** /orgs/{orgId}/api/v1/agents/agent-card/verify | Verify a signed A2A agent card


# **action_record_keys**
> ActionRecordKeysResponse action_record_keys(org_id)

Public keys of the signed action records

Every key that signed an action record of the organization, as a JWK Set. A rotated, revoked or removed key stays listed, so that older records keep verifying; `lumo_key_status` gives its state. Public and cacheable (Cache-Control: public, max-age=3600). Do not use this document to verify tokens.

### Example


```python
import lumoauth_api_client
from lumoauth_api_client.models.action_record_keys_response import ActionRecordKeysResponse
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
    api_instance = lumoauth_api_client.AgentsApi(api_client)
    org_id = 'org_id_example' # str | 

    try:
        # Public keys of the signed action records
        api_response = api_instance.action_record_keys(org_id)
        print("The response of AgentsApi->action_record_keys:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AgentsApi->action_record_keys: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 

### Return type

[**ActionRecordKeysResponse**](ActionRecordKeysResponse.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | JWK Set |  -  |
**404** | invalid_tenant: unknown or inactive organization. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **agent_approval_redeem**
> AgentApprovalRedeemResponse agent_approval_redeem(org_id, token, agent_approval_redeem_request=agent_approval_redeem_request)

Spend one use of an approved action, for one exact call.

The agent's enforcement code calls this BEFORE it runs the approved
call, and runs the call only when the answer is 200 with
`redeemed: true`. An approval says yes once (or `max_uses` times),
within ten minutes of the decision.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.agent_approval_redeem_request import AgentApprovalRedeemRequest
from lumoauth_api_client.models.agent_approval_redeem_response import AgentApprovalRedeemResponse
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
    api_instance = lumoauth_api_client.AgentsApi(api_client)
    org_id = 'org_id_example' # str | 
    token = 'token_example' # str | 
    agent_approval_redeem_request = lumoauth_api_client.AgentApprovalRedeemRequest() # AgentApprovalRedeemRequest |  (optional)

    try:
        # Spend one use of an approved action, for one exact call.
        api_response = api_instance.agent_approval_redeem(org_id, token, agent_approval_redeem_request=agent_approval_redeem_request)
        print("The response of AgentsApi->agent_approval_redeem:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AgentsApi->agent_approval_redeem: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **token** | **str**|  | 
 **agent_approval_redeem_request** | [**AgentApprovalRedeemRequest**](AgentApprovalRedeemRequest.md)|  | [optional] 

### Return type

[**AgentApprovalRedeemResponse**](AgentApprovalRedeemResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The use is spent. Run the call. |  -  |
**400** | Do not run the call. &#x60;invalid_request&#x60; (see &#x60;field&#x60;), &#x60;call_required&#x60; or &#x60;amount_required&#x60;. The body carries &#x60;redeemed: false&#x60;. |  -  |
**403** | Caller is not an agent, the request belongs to another agent, or the token is a test token or scope-narrowed. |  -  |
**404** | Organization or approval request not found. |  -  |
**409** | Do not run the call. &#x60;not_approved&#x60;, &#x60;call_mismatch&#x60;, &#x60;amount_mismatch&#x60; or &#x60;grant_used&#x60;. |  -  |
**410** | Do not run the call. &#x60;grant_not_active&#x60;: more than ten minutes passed since the decision. |  -  |
**429** | Do not run the call. &#x60;limit_exceeded&#x60; (a limit rule, with &#x60;limit&#x60; and &#x60;Retry-After&#x60;) or &#x60;rate_limited&#x60;. |  -  |
**503** | Do not run the call. The redemption could not be recorded. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **agents_me_tool_calls**
> AgentsMeToolCallsResponse agents_me_tool_calls(org_id, agents_me_tool_calls_request)

Report the tool calls that the agent's host gated

Records each call as an agent.tool_call.reported audit entry and as one signed action record of kind report, both marked as reported by the agent. Send what the host knows after a call: the tool, how the gate decided (allowed or denied by LumoAuth, approved, refused or expired by a person, blocked by the host's own rules) and the outcome. Never send arguments or results: arguments_sha256 identifies the arguments, and an unknown field is refused. Up to 50 calls per report. Agent credentials only; portal test tokens and scope-narrowed tokens are refused. Rate limited per agent.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.agents_me_tool_calls_request import AgentsMeToolCallsRequest
from lumoauth_api_client.models.agents_me_tool_calls_response import AgentsMeToolCallsResponse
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
    api_instance = lumoauth_api_client.AgentsApi(api_client)
    org_id = 'org_id_example' # str | 
    agents_me_tool_calls_request = lumoauth_api_client.AgentsMeToolCallsRequest() # AgentsMeToolCallsRequest | 

    try:
        # Report the tool calls that the agent's host gated
        api_response = api_instance.agents_me_tool_calls(org_id, agents_me_tool_calls_request)
        print("The response of AgentsApi->agents_me_tool_calls:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AgentsApi->agents_me_tool_calls: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **agents_me_tool_calls_request** | [**AgentsMeToolCallsRequest**](AgentsMeToolCallsRequest.md)|  | 

### Return type

[**AgentsMeToolCallsResponse**](AgentsMeToolCallsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Recorded. |  -  |
**400** | invalid_request: calls is missing, empty or longer than 50, or a call has an unknown field or an invalid value (the description names it). |  -  |
**403** | test_token_not_accepted, cross_tenant or insufficient_scope (the token was narrowed with a scope). |  -  |
**429** | rate_limited: too many reports from this agent. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **ask**
> AskResponse ask(org_id, ask_request)

Agent-friendly permission check (Natural Language style)

POST /orgs/{orgId}/api/v1/agents/ask
Body: {
  "action": "document:read",
  "context": {"id": "123"}
}

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.ask_request import AskRequest
from lumoauth_api_client.models.ask_response import AskResponse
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
    api_instance = lumoauth_api_client.AgentsApi(api_client)
    org_id = 'org_id_example' # str | 
    ask_request = lumoauth_api_client.AskRequest() # AskRequest | 

    try:
        # Agent-friendly permission check (Natural Language style)
        api_response = api_instance.ask(org_id, ask_request)
        print("The response of AgentsApi->ask:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AgentsApi->ask: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **ask_request** | [**AskRequest**](AskRequest.md)|  | 

### Return type

[**AskResponse**](AskResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Authorization decision for the requested action. |  -  |
**400** | Missing required field: action; invalid_request: audit is not denials or always, or arguments_digest is not sha256: and 64 hexadecimal characters; or invalid_action: an agent wrote the action in the dot form (invoices.read). Agents write &lt;resource&gt;:&lt;action&gt; (invoices:read); a user&#39;s action is a permission slug. |  -  |
**403** | plan_limit_reached: the Ask API calls that the plan includes for this month are used (plans without overage only). |  -  |
**429** | budget_exceeded: the agent budget is spent. Retry-After holds the seconds until the spent window starts again. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **attest**
> AttestResponse attest(org_id, agent_id, attest_request)

Workload attestation: exchange a cloud OIDC token for an agent access token

Public (the attestation token is the credential). The agent runtime presents a cloud-issued OIDC token (GitHub Actions, GCP, AWS IRSA, Kubernetes, Azure, SPIFFE, …); its signature is verified against the issuer JWKS and its subject against the agent's registered workload identity binding. Rate limited per IP and per agent; every rejection is the same generic 401.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.attest_request import AttestRequest
from lumoauth_api_client.models.attest_response import AttestResponse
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
    api_instance = lumoauth_api_client.AgentsApi(api_client)
    org_id = 'org_id_example' # str | 
    agent_id = 'agent_id_example' # str | 
    attest_request = lumoauth_api_client.AttestRequest() # AttestRequest | 

    try:
        # Workload attestation: exchange a cloud OIDC token for an agent access token
        api_response = api_instance.attest(org_id, agent_id, attest_request)
        print("The response of AgentsApi->attest:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AgentsApi->attest: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **agent_id** | **str**|  | 
 **attest_request** | [**AttestRequest**](AttestRequest.md)|  | 

### Return type

[**AttestResponse**](AttestResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Attestation accepted: a short-lived (15 minute) LumoAuth access token scoped to the agent&#39;s capabilities, or to the subset named by the optional &#x60;scope&#x60; field of the request body. Sent with a &#x60;DPoP&#x60; header, the token is DPoP-bound (token_type DPoP, cnf.jkt). |  -  |
**400** | invalid_json, missing_attestation_token, invalid_scope, invalid_dpop_proof, or use_dpop_nonce with a DPoP-Nonce header when the organization requires server nonces. The nonce challenge comes before the attestation token is checked (it stays unspent) and before the budget is charged: resend the same request with a proof that carries the nonce. |  * DPoP-Nonce - Fresh server nonce when the request carried a DPoP proof (RFC 9449 §8). <br>  |
**401** | attestation_rejected — generic for unknown agent, inactive agent / organization, or a token that failed verification. |  -  |
**403** | access_policy_denied — a conditional access policy refused the agent (reason code included). |  -  |
**404** | tenant_not_found. |  -  |
**429** | rate_limit_exceeded (Retry-After: 60), or budget_exceeded: the agent&#39;s budget is spent (Retry-After: seconds until the spent window ends). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **authorize_mcp**
> AuthorizeMcpResponse authorize_mcp(org_id, authorize_mcp_request)

Per-MCP-tool authorization for the authenticated agent (dx B3).

An AGENT asks about itself: "may I invoke <server>/<tool>?" — with its
own credential, before it calls the tool. Zanzibar-backed allow/deny
(tool-level or server-wide grant), audited either way.

An MCP SERVER must not use this endpoint: it would have to forward the
agent's token (MCP 2026-07-28 forbids token passthrough). Servers call
POST /orgs/{orgId}/api/v1/mcp/servers/{serverId}/tools/authorize with
their own client-credentials token instead
({@see \McpAuthorizationController::authorizeTool()}).

POST /orgs/{orgId}/api/v1/agents/me/mcp/authorize
Body: { "server_id": "mcp_0123…", "tool": "send_payment_reminder" }

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.authorize_mcp_request import AuthorizeMcpRequest
from lumoauth_api_client.models.authorize_mcp_response import AuthorizeMcpResponse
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
    api_instance = lumoauth_api_client.AgentsApi(api_client)
    org_id = 'org_id_example' # str | 
    authorize_mcp_request = lumoauth_api_client.AuthorizeMcpRequest() # AuthorizeMcpRequest | 

    try:
        # Per-MCP-tool authorization for the authenticated agent (dx B3).
        api_response = api_instance.authorize_mcp(org_id, authorize_mcp_request)
        print("The response of AgentsApi->authorize_mcp:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AgentsApi->authorize_mcp: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **authorize_mcp_request** | [**AuthorizeMcpRequest**](AuthorizeMcpRequest.md)|  | 

### Return type

[**AuthorizeMcpResponse**](AuthorizeMcpResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Allowed — the agent may invoke the tool. |  -  |
**403** | Denied — no matching per-tool or server-wide grant. |  -  |
**400** | server_id and tool are required, or contain forbidden characters, or are too long together. |  -  |
**404** | unknown_server — server_id is not an active MCP server of this organization. |  -  |
**429** | budget_exceeded: the agent budget is spent. Retry-After holds the seconds until the spent window starts again. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **create_approval**
> CreateApprovalResponse create_approval(org_id, create_approval_request)

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.create_approval_request import CreateApprovalRequest
from lumoauth_api_client.models.create_approval_response import CreateApprovalResponse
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
    api_instance = lumoauth_api_client.AgentsApi(api_client)
    org_id = 'org_id_example' # str | 
    create_approval_request = lumoauth_api_client.CreateApprovalRequest() # CreateApprovalRequest | 

    try:
        api_response = api_instance.create_approval(org_id, create_approval_request)
        print("The response of AgentsApi->create_approval:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AgentsApi->create_approval: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **create_approval_request** | [**CreateApprovalRequest**](CreateApprovalRequest.md)|  | 

### Return type

[**CreateApprovalResponse**](CreateApprovalResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**201** | Approval request created and delivered (see &#x60;delivery&#x60;). |  -  |
**202** | User has no push device; an email sign-in fallback link was sent. |  -  |
**400** | Invalid JSON, task_id, reason, impact, expires_in, meta (invalid_meta names the field) or authorization_details (invalid_authorization_details names the field), or on_behalf_of_required: on_behalf_of was left out and the agent has no owner. |  -  |
**403** | Caller is not an agent, belongs to another organization, presents a scope-narrowed token (insufficient_scope), lacks delegation permission for a named user (delegation_not_permitted), or plan_limit_reached: the agent approvals that the plan includes for this month are used. |  -  |
**409** | owner_unavailable: on_behalf_of was left out and the owner&#39;s account cannot answer (deactivated, blocked or deleted). |  -  |
**404** | Organization or target user not found. |  -  |
**428** | User has no enrolled push device, no approval channel receives the request, and the email fallback could not be sent. |  -  |
**429** | Rate limited (per organization, agent and user); &#x60;limit_exceeded&#x60;: a limit rule of the organization refuses the action (with &#x60;limit&#x60; and &#x60;Retry-After&#x60;); &#x60;too_many_pending_approvals&#x60;: too many requests of this agent, or for this person, already wait for an answer. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_agent_card**
> SignedAgentCard get_agent_card(org_id, agent_id)

Signed A2A agent card

Public. Returns the JWS-signed A2A AgentCard of an active agent that has published an A2A endpoint. Cacheable (Cache-Control: public, max-age=300).

### Example


```python
import lumoauth_api_client
from lumoauth_api_client.models.signed_agent_card import SignedAgentCard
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
    api_instance = lumoauth_api_client.AgentsApi(api_client)
    org_id = 'org_id_example' # str | 
    agent_id = 'agent_id_example' # str | 

    try:
        # Signed A2A agent card
        api_response = api_instance.get_agent_card(org_id, agent_id)
        print("The response of AgentsApi->get_agent_card:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AgentsApi->get_agent_card: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **agent_id** | **str**|  | 

### Return type

[**SignedAgentCard**](SignedAgentCard.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The A2A AgentCard with a detached JWS signature over its JCS-canonical content (signatures[].protected + signature, verifiable against this organization&#39;s JWKS). |  -  |
**404** | not_found — unknown organization, or the agent is unknown, inactive or has no published A2A card. |  -  |
**429** | rate_limited — too many card requests from this address (Retry-After). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_approval_status**
> GetApprovalStatusResponse get_approval_status(org_id, token)

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.get_approval_status_response import GetApprovalStatusResponse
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
    api_instance = lumoauth_api_client.AgentsApi(api_client)
    org_id = 'org_id_example' # str | 
    token = 'token_example' # str | 

    try:
        api_response = api_instance.get_approval_status(org_id, token)
        print("The response of AgentsApi->get_approval_status:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AgentsApi->get_approval_status: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **token** | **str**|  | 

### Return type

[**GetApprovalStatusResponse**](GetApprovalStatusResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Current status of the approval request. |  -  |
**403** | Caller is not an agent, or the request belongs to another agent. |  -  |
**404** | Organization or approval request not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_current_agent**
> GetCurrentAgentResponse get_current_agent(org_id)

Get details about the currently authenticated agent

GET /orgs/{orgId}/api/v1/agents/me

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.get_current_agent_response import GetCurrentAgentResponse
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
    api_instance = lumoauth_api_client.AgentsApi(api_client)
    org_id = 'org_id_example' # str | 

    try:
        # Get details about the currently authenticated agent
        api_response = api_instance.get_current_agent(org_id)
        print("The response of AgentsApi->get_current_agent:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AgentsApi->get_current_agent: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 

### Return type

[**GetCurrentAgentResponse**](GetCurrentAgentResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Identity, capabilities, and workspace of the authenticated principal. |  -  |
**401** | Unauthorized — no authenticated principal. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **poll_agent_enrollment**
> PollAgentEnrollmentResponse poll_agent_enrollment(org_id, poll_agent_enrollment_request)

Poll an agent enrollment (no credential)

Polled by the setup command with its enrollment code, no faster than the interval (RFC 8628 §3.4 style). While nobody has decided: 400 authorization_pending; polled too fast: 400 slow_down (and the interval grows by 5 seconds); refused: 400 access_denied; after expiry, for an unknown code, or once the result was delivered: 400 expired_token. Approved: 200 with the agent id, once. The enrollment code is not a credential of the agent: the result names the agent, the private key that authenticates it never leaves the machine.

### Example


```python
import lumoauth_api_client
from lumoauth_api_client.models.poll_agent_enrollment_request import PollAgentEnrollmentRequest
from lumoauth_api_client.models.poll_agent_enrollment_response import PollAgentEnrollmentResponse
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
    api_instance = lumoauth_api_client.AgentsApi(api_client)
    org_id = 'org_id_example' # str | 
    poll_agent_enrollment_request = lumoauth_api_client.PollAgentEnrollmentRequest() # PollAgentEnrollmentRequest | 

    try:
        # Poll an agent enrollment (no credential)
        api_response = api_instance.poll_agent_enrollment(org_id, poll_agent_enrollment_request)
        print("The response of AgentsApi->poll_agent_enrollment:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AgentsApi->poll_agent_enrollment: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **poll_agent_enrollment_request** | [**PollAgentEnrollmentRequest**](PollAgentEnrollmentRequest.md)|  | 

### Return type

[**PollAgentEnrollmentResponse**](PollAgentEnrollmentResponse.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Approved. Delivered once; later polls answer expired_token. |  -  |
**400** | authorization_pending, slow_down, access_denied, expired_token or invalid_request. |  -  |
**404** | Unknown organization. |  -  |
**429** | too_many_requests: too many polls from this address (Retry-After). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **register_agent**
> RegisterAgentResponse register_agent(org_id, register_agent_request)

Register (or re-register) an agent

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.register_agent_request import RegisterAgentRequest
from lumoauth_api_client.models.register_agent_response import RegisterAgentResponse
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
    api_instance = lumoauth_api_client.AgentsApi(api_client)
    org_id = 'org_id_example' # str | 
    register_agent_request = lumoauth_api_client.RegisterAgentRequest() # RegisterAgentRequest | 

    try:
        # Register (or re-register) an agent
        api_response = api_instance.register_agent(org_id, register_agent_request)
        print("The response of AgentsApi->register_agent:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AgentsApi->register_agent: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **register_agent_request** | [**RegisterAgentRequest**](RegisterAgentRequest.md)|  | 

### Return type

[**RegisterAgentResponse**](RegisterAgentResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Registered agent |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **report_agent_usage**
> ReportAgentUsageResponse report_agent_usage(org_id, admin_agents_report_usage_request)

Report the model tokens and cost that the agent used

Adds the reported tokens and cost to the agent's budget windows (current UTC hour, day and month). LumoAuth does not see model calls, so token and cost limits apply only to usage that is reported here or through the Admin API. The report adds no API call and is accepted even when the budget is spent. Agent credentials only; portal test tokens are refused. Rate limited per agent.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_agents_report_usage_request import AdminAgentsReportUsageRequest
from lumoauth_api_client.models.report_agent_usage_response import ReportAgentUsageResponse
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
    api_instance = lumoauth_api_client.AgentsApi(api_client)
    org_id = 'org_id_example' # str | 
    admin_agents_report_usage_request = lumoauth_api_client.AdminAgentsReportUsageRequest() # AdminAgentsReportUsageRequest | 

    try:
        # Report the model tokens and cost that the agent used
        api_response = api_instance.report_agent_usage(org_id, admin_agents_report_usage_request)
        print("The response of AgentsApi->report_agent_usage:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AgentsApi->report_agent_usage: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **admin_agents_report_usage_request** | [**AdminAgentsReportUsageRequest**](AdminAgentsReportUsageRequest.md)|  | 

### Return type

[**ReportAgentUsageResponse**](ReportAgentUsageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Recorded. &#x60;budget&#x60; has the same shape as &#x60;budget_policy&#x60; in UserInfo; &#x60;exhausted: true&#x60; means that the next metered call gets 429. |  -  |
**400** | invalid_request: tokens or cost_usd is missing, negative, too large or not a number. |  -  |
**403** | test_token_not_accepted, cross_tenant or insufficient_scope (the token was narrowed with a scope). |  -  |
**429** | rate_limited: too many reports from this agent. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **start_agent_enrollment**
> StartAgentEnrollmentResponse start_agent_enrollment(org_id, start_agent_enrollment_request)

Start an agent enrollment (no credential)

The setup command of a personal agent sends its public key and the capabilities it asks for, and gets a user code to show its owner. A signed-in person with permission to create agents opens verification_uri, types the code, checks the key fingerprint against the one in the terminal, adjusts the checklist and approves; the machine then polls the token endpoint of the enrollment for the agent id. No credential is sent or needed. Text is cleaned like any untrusted text; exactly one public key is accepted. The risk, label and checked members of a capability are the machine's own description: the approval page shows the scope itself, grades it from the scope, and pre-ticks only capabilities that it reads as plain reads. Rate limited per client address and per organization. An organization holds at most 20 waiting requests and one client address at most 3; when a queue is full, a new request replaces a waiting one that nobody has opened on the approval page, and that one then answers expired_token.

### Example


```python
import lumoauth_api_client
from lumoauth_api_client.models.start_agent_enrollment_request import StartAgentEnrollmentRequest
from lumoauth_api_client.models.start_agent_enrollment_response import StartAgentEnrollmentResponse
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
    api_instance = lumoauth_api_client.AgentsApi(api_client)
    org_id = 'org_id_example' # str | 
    start_agent_enrollment_request = lumoauth_api_client.StartAgentEnrollmentRequest() # StartAgentEnrollmentRequest | 

    try:
        # Start an agent enrollment (no credential)
        api_response = api_instance.start_agent_enrollment(org_id, start_agent_enrollment_request)
        print("The response of AgentsApi->start_agent_enrollment:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AgentsApi->start_agent_enrollment: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **start_agent_enrollment_request** | [**StartAgentEnrollmentRequest**](StartAgentEnrollmentRequest.md)|  | 

### Return type

[**StartAgentEnrollmentResponse**](StartAgentEnrollmentResponse.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**201** | Enrollment started. Show user_code, verification_uri and key_fingerprint to the person; keep enrollment_code secret and poll with it. |  -  |
**400** | invalid_request; error_description names the field. |  -  |
**404** | Unknown organization. |  -  |
**429** | too_many_requests: rate limited, or every waiting request that could give way is open on the approval page (Retry-After). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **verify_agent_card**
> VerifyAgentCardResponse verify_agent_card(org_id, request_body)

Verify a signed A2A agent card

Authenticated (user, agent or API key of this organization). The body is the signed card itself, or {"card": {...}, "jwks_uri": "https://..."} to verify against an external issuer's key set (SSRF-guarded); by default the organization's own JWKS is used.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.verify_agent_card_response import VerifyAgentCardResponse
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
    api_instance = lumoauth_api_client.AgentsApi(api_client)
    org_id = 'org_id_example' # str | 
    request_body = None # Dict[str, object] | 

    try:
        # Verify a signed A2A agent card
        api_response = api_instance.verify_agent_card(org_id, request_body)
        print("The response of AgentsApi->verify_agent_card:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AgentsApi->verify_agent_card: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **request_body** | [**Dict[str, object]**](object.md)|  | 

### Return type

[**VerifyAgentCardResponse**](VerifyAgentCardResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Verification result — 200 for both outcomes. valid&#x3D;true carries signer and card_summary; valid&#x3D;false carries error. |  -  |
**400** | invalid_request — body is not a JSON agent card. |  -  |
**403** | Caller does not belong to this organization. |  -  |
**404** | Unknown organization. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

