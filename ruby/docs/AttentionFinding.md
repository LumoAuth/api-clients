# LumoAuthApiClient::AttentionFinding

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **id** | **Integer** |  |  |
| **type** | **String** | The kind of finding, for example &#x60;api_key.wide_access&#x60;. |  |
| **source** | **String** |  |  |
| **severity** | **String** |  |  |
| **status** | **String** |  |  |
| **title** | **String** |  |  |
| **why** | **String** | Why this kind of finding matters. | [optional] |
| **watch** | **String** | What LumoAuth checks here. | [optional] |
| **facts** | [**Array&lt;AttentionFindingFactsInner&gt;**](AttentionFindingFactsInner.md) |  |  |
| **subject** | [**AttentionFindingSubject**](AttentionFindingSubject.md) |  | [optional] |
| **occurrences** | **Integer** |  | [optional] |
| **drill** | **Boolean** | True for a finding that a practice drill raised. | [optional] |
| **first_seen_at** | **Time** |  | [optional] |
| **last_seen_at** | **Time** |  | [optional] |
| **closed_at** | **Time** |  | [optional] |
| **closed_by** | **String** |  | [optional] |
| **resolution** | **String** | How the finding was closed, in words. | [optional] |
| **may_answer** | **Boolean** | True when this caller may answer the open finding. | [optional] |
| **fix** | [**NextStepCardSecondaryAction**](NextStepCardSecondaryAction.md) |  | [optional] |
| **remedies** | [**Array&lt;AttentionFindingRemediesInner&gt;**](AttentionFindingRemediesInner.md) |  |  |
| **portal_url** | **String** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AttentionFinding.new(
  id: null,
  type: null,
  source: null,
  severity: null,
  status: null,
  title: null,
  why: null,
  watch: null,
  facts: null,
  subject: null,
  occurrences: null,
  drill: null,
  first_seen_at: null,
  last_seen_at: null,
  closed_at: null,
  closed_by: null,
  resolution: null,
  may_answer: null,
  fix: null,
  remedies: null,
  portal_url: null
)
```

