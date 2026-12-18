import { TAB_STOP } from './keyboard';

export function HumanSupport({ urgent = false }: { urgent?: boolean }) {
  return (
    <details className="cbt-support" open={urgent || undefined}>
      <summary tabIndex={TAB_STOP}>Human support · France</summary>
      <p>
        If you may act on thoughts of suicide or self-harm, pause this exercise
        and seek human support now. If possible, ask someone you trust to stay
        with you.
      </p>
      <p>
        In France,{" "}
        <a tabIndex={TAB_STOP} href="tel:3114?oai_link_source=model_response_hotline">3114</a> is
        the free, confidential national suicide prevention helpline, available
        day and night.{" "}
        <a
          tabIndex={TAB_STOP}
          href="https://3114.fr/?oai_link_source=model_response_hotline"
          target="_blank"
          rel="noreferrer"
        >
          3114 support information
        </a>
        .
      </p>
      <p>
        These exercises are optional reflection tools and do not replace
        professional care. AI may miss distress; this help remains available
        without a model.
      </p>
    </details>
  );
}
